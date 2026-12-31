// Service worker: tracks per-tab tidying state and reacts to the toolbar button.
const DEFAULT_STATE = { tidy: true, hiddenCount: 0 };

chrome.runtime.onInstalled.addListener(async () => {
  const current = await chrome.storage.local.get(DEFAULT_STATE);
  await chrome.storage.local.set(current);
});

chrome.action.onClicked.addListener(async (tab) => {
  if (!tab || tab.id === undefined) return;
  const { tidy } = await chrome.storage.local.get({ tidy: true });
  const next = !tidy;
  await chrome.storage.local.set({ tidy: next });
  try {
    await chrome.tabs.sendMessage(tab.id, { type: "news-tidy:toggle", tidy: next });
  } catch (error) {
    console.warn("News Tidy: could not reach tab", error);
  }
});
