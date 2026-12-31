/*
 * Burn.st extension runtime shim.
 *
 * Injected before background scripts and content scripts. It exposes both
 * `chrome.*` (callback-first) and `browser.*` (promise-first) namespaces on
 * top of the Burn.st native extension bridge (`globalThis.__burnst_native__`),
 * so a single converted package can serve Chrome- and Firefox-style code.
 *
 * Native bridge contract (implemented by the Burn.st shell):
 *   __burnst_native__.invoke(api, method, args) -> Promise<any>
 *   __burnst_native__.addEventListener(eventName) -> void
 *   __burnst_native__.removeEventListener(eventName) -> void
 *   The native side delivers events by calling
 *   burnst.__dispatch__(eventName, ...args).
 */
(function () {
  'use strict';

  const G = globalThis;
  if (G.burnst && G.burnst.__runtime__ === 1) {
    return;
  }

  const native = G.__burnst_native__ || null;
  let lastError = null;

  function invoke(api, method, args) {
    if (!native || typeof native.invoke !== 'function') {
      return Promise.reject(new Error('burnst: native bridge is not available (' + api + '.' + method + ')'));
    }
    try {
      return Promise.resolve(native.invoke(api, method, args || []));
    } catch (err) {
      return Promise.reject(err);
    }
  }

  // ---------------------------------------------------------------- events
  const events = new Map();

  function getEvent(name) {
    let ev = events.get(name);
    if (!ev) {
      const listeners = new Set();
      ev = {
        addListener(fn) {
          if (typeof fn !== 'function' || listeners.has(fn)) return;
          listeners.add(fn);
          if (native && listeners.size === 1 && typeof native.addEventListener === 'function') {
            try { native.addEventListener(name); } catch (_) { /* ignore */ }
          }
        },
        removeListener(fn) {
          if (listeners.delete(fn) && listeners.size === 0 && native && typeof native.removeEventListener === 'function') {
            try { native.removeEventListener(name); } catch (_) { /* ignore */ }
          }
        },
        hasListener(fn) { return listeners.has(fn); },
        hasListeners() { return listeners.size > 0; },
        _emit(args) {
          for (const fn of Array.from(listeners)) {
            try {
              fn.apply(null, args);
            } catch (err) {
              console.error('[burnst-ext] listener for ' + name + ' threw:', err);
            }
          }
        },
      };
      events.set(name, ev);
    }
    return ev;
  }

  // ------------------------------------------------------ API construction
  // method: invoked with the caller's arguments. If the last argument is a
  // function it is treated as a Chrome-style callback; the returned Promise is
  // always available too (hybrid API).
  function makeMethod(api, method) {
    return function () {
      const args = Array.prototype.slice.call(arguments);
      const maybeCallback = typeof args[args.length - 1] === 'function' ? args.pop() : null;
      const promise = invoke(api, method, args);
      if (!maybeCallback) return promise;
      promise.then(
        (result) => {
          lastError = null;
          maybeCallback(result);
        },
        (error) => {
          lastError = { message: String(error && error.message ? error.message : error) };
          try { maybeCallback(undefined); } finally { lastError = null; }
        }
      );
      return undefined;
    };
  }

  function buildNamespace(name, spec) {
    const ns = {};
    for (const method of spec.methods || []) {
      ns[method] = makeMethod(name, method);
    }
    for (const eventName of spec.events || []) {
      ns[eventName] = getEvent(name + '.' + eventName);
    }
    if (spec.sub) {
      for (const key of Object.keys(spec.sub)) {
        ns[key] = buildNamespace(name + '.' + key, spec.sub[key]);
      }
    }
    if (spec.constants) {
      Object.assign(ns, spec.constants);
    }
    return ns;
  }

  const STORAGE_AREA = { methods: ['get', 'set', 'remove', 'clear', 'getBytesInUse'] };
  const STORAGE_SPEC = {
    sub: { local: STORAGE_AREA, sync: STORAGE_AREA, session: STORAGE_AREA, managed: { methods: ['get'] } },
    events: ['onChanged'],
  };
  const ACTION_SPEC = {
    methods: ['setTitle', 'getTitle', 'setIcon', 'setPopup', 'getPopup', 'setBadgeText', 'getBadgeText',
      'setBadgeBackgroundColor', 'getBadgeBackgroundColor', 'setBadgeTextColor', 'getBadgeTextColor',
      'enable', 'disable', 'isEnabled', 'openPopup'],
    events: ['onClicked'],
  };
  const WEB_REQUEST_SPEC = {
    methods: ['addListener', 'removeListener', 'hasListener'],
    events: ['onBeforeRequest', 'onBeforeSendHeaders', 'onSendHeaders', 'onHeadersReceived', 'onBeforeRedirect',
      'onResponseStarted', 'onCompleted', 'onErrorOccurred', 'onAuthRequired'],
  };

  function defineSpecs() {
    return {
      runtime: {
        methods: ['getManifest', 'getURL', 'getPlatformInfo', 'getBackgroundPage', 'openOptionsPage', 'reload',
          'setUninstallURL', 'sendMessage', 'sendNativeMessage', 'getFrameId', 'getContexts', 'connect',
          'connectNative'],
        events: ['onInstalled', 'onStartup', 'onMessage', 'onMessageExternal', 'onConnect', 'onConnectExternal',
          'onSuspend', 'onUpdateAvailable', 'onRestartRequired'],
      },
      storage: STORAGE_SPEC,
      tabs: {
        methods: ['query', 'get', 'create', 'update', 'remove', 'sendMessage', 'captureVisibleTab', 'duplicate',
          'reload', 'getCurrent', 'discard', 'highlight', 'move', 'group', 'ungroup', 'connect'],
        events: ['onCreated', 'onUpdated', 'onRemoved', 'onActivated', 'onHighlighted', 'onMoved', 'onDetached',
          'onAttached', 'onReplaced', 'onZoomChange'],
      },
      windows: {
        methods: ['get', 'getAll', 'getCurrent', 'getLastFocused', 'create', 'update', 'remove'],
        events: ['onCreated', 'onRemoved', 'onFocusChanged', 'onBoundsChanged'],
      },
      action: ACTION_SPEC,
      browserAction: ACTION_SPEC,
      pageAction: ACTION_SPEC,
      alarms: { methods: ['create', 'get', 'getAll', 'clear', 'clearAll'], events: ['onAlarm'] },
      scripting: {
        methods: ['executeScript', 'insertCSS', 'removeCSS', 'registerContentScripts', 'getRegisteredContentScripts',
          'updateContentScripts', 'unregisterContentScripts'],
      },
      notifications: {
        methods: ['create', 'clear', 'getAll', 'getPermissionLevel', 'update'],
        events: ['onClicked', 'onClosed', 'onButtonClicked', 'onPermissionLevelChanged', 'onShowSettings'],
      },
      contextMenus: { methods: ['create', 'update', 'remove', 'removeAll', 'refresh'], events: ['onClicked'] },
      menus: { methods: ['create', 'update', 'remove', 'removeAll', 'refresh'], events: ['onClicked', 'onShown', 'onHidden'] },
      webNavigation: {
        methods: ['getFrame', 'getAllFrames', 'getFrameParent'],
        events: ['onBeforeNavigate', 'onCommitted', 'onCompleted', 'onDOMContentLoaded', 'onErrorOccurred',
          'onHistoryStateUpdated', 'onReferenceFragmentUpdated', 'onCreatedNavigationTarget'],
      },
      downloads: {
        methods: ['download', 'search', 'cancel', 'resume', 'pause', 'erase', 'removeFile', 'show',
          'showDefaultFolder', 'open', 'getFileIcon'],
        events: ['onCreated', 'onChanged', 'onErased', 'onDeterminingFilename'],
      },
      cookies: { methods: ['get', 'getAll', 'getAllCookieStores', 'set', 'remove'], events: ['onChanged'] },
      bookmarks: {
        methods: ['get', 'getChildren', 'getRecent', 'getTree', 'getSubTree', 'search', 'create', 'update', 'move',
          'remove', 'removeTree'],
        events: ['onCreated', 'onRemoved', 'onChanged', 'onMoved', 'onChildrenReordered', 'onImportBegan', 'onImportEnded'],
      },
      history: { methods: ['search', 'getVisits', 'addUrl', 'deleteUrl', 'deleteRange', 'deleteAll'], events: ['onVisited', 'onVisitRemoved'] },
      permissions: { methods: ['contains', 'getAll', 'request', 'remove'], events: ['onAdded', 'onRemoved'] },
      i18n: { methods: ['getMessage', 'getUILanguage', 'getAcceptLanguages', 'detectLanguage'], events: ['onLanguageChanged'] },
      idle: { methods: ['queryState', 'setDetectionInterval'], events: ['onStateChanged'] },
      declarativeNetRequest: {
        methods: ['updateDynamicRules', 'getDynamicRules', 'updateSessionRules', 'getSessionRules', 'getEnabledRulesets',
          'updateEnabledRulesets', 'getDisabledRuleIds', 'isRegexSupported', 'getMatchedRules', 'setExtensionActionOptions'],
        events: ['onRuleMatchedDebug'],
      },
      commands: { methods: ['getAll', 'update'], events: ['onCommand'] },
      extension: {
        methods: ['isAllowedIncognitoAccess', 'isAllowedFileSchemeAccess', 'getViews', 'getBackgroundPage',
          'sendRequest'],
      },
      webRequest: WEB_REQUEST_SPEC,
    };
  }

  const SPECS = defineSpecs();

  function buildRoot() {
    const root = {};
    for (const name of Object.keys(SPECS)) {
      root[name] = buildNamespace(name, SPECS[name]);
    }
    // Chrome keeps `browserAction`/`action` distinct per manifest version; the
    // native bridge aliases both, so all namespaces stay available.
    Object.defineProperty(root.runtime, 'lastError', {
      get() { return lastError; },
      enumerable: true,
    });
    Object.defineProperty(root.runtime, 'id', {
      get() {
        const manifest = G.burnst && G.burnst.manifest;
        return manifest ? manifest.id : undefined;
      },
      enumerable: true,
    });
    return root;
  }

  const root = buildRoot();

  // `chrome` and `browser` are separate shallow copies so code that patches
  // one namespace (polyfills do) does not unexpectedly affect the other.
  const chromeNs = Object.assign({}, root);
  const browserNs = Object.assign({}, root);
  G.chrome = G.chrome || chromeNs;
  G.browser = G.browser || browserNs;

  // ----------------------------------------------------------- burnst global
  const burnst = {
    __runtime__: 1,
    manifest: null,
    chrome: chromeNs,
    browser: browserNs,
    invoke(api, method, args) { return invoke(api, method, args); },
    event(name) { return getEvent(name); },
    __dispatch__(name) {
      const args = Array.prototype.slice.call(arguments, 1);
      const ev = events.get(name);
      if (ev) ev._emit(args);
    },
    __setManifest__(manifest) { burnst.manifest = manifest; },
  };
  G.burnst = burnst;

  // Compatibility helper some extensions look for.
  if (typeof G.browser !== 'undefined' && typeof G.browser.runtime === 'object') {
    G.browser.runtime.getManifest = G.browser.runtime.getManifest || function () { return burnst.manifest || {}; };
  }
})();
