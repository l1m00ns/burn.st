//! Mapping from Chrome / Firefox extension permissions to Burn.st capabilities.
//!
//! `Full` means the capability has a dedicated implementation in the Burn.st
//! extension runtime, `Partial` means the API exists but only a subset of its
//! behaviour is guaranteed, `None` means the permission is recognised but
//! cannot be honoured and the converted extension must degrade gracefully.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Full,
    Partial,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionInfo {
    /// Canonical capability name exposed to the Burn.st runtime.
    pub capability: &'static str,
    pub support: Support,
}

use Support::{Full, None as Unsupported, Partial};

/// Translate a permission string. Returns `None` for unknown permissions.
pub fn translate(permission: &str) -> Option<PermissionInfo> {
    let (capability, support) = match permission {
        "activeTab" => ("activeTab", Full),
        "alarms" => ("alarms", Full),
        "bookmarks" => ("bookmarks", Full),
        "browsingData" => ("browsingData", Full),
        "clipboardRead" | "clipboardWrite" => ("clipboard", Full),
        "contentSettings" => ("contentSettings", Partial),
        "contextMenus" | "menus" => ("menus", Full),
        "cookies" => ("cookies", Full),
        "declarativeNetRequest" | "declarativeNetRequestWithHostAccess" => ("shield", Full),
        "declarativeNetRequestFeedback" => ("shield", Partial),
        "downloads" | "downloads.open" | "downloads.ui" => ("downloads", Full),
        "fontSettings" => ("fontSettings", Partial),
        "geolocation" => ("geolocation", Partial),
        "history" => ("history", Full),
        "idle" => ("idle", Full),
        "management" => ("management", Partial),
        "notifications" => ("notifications", Full),
        "offscreen" => ("offscreen", Partial),
        "pageCapture" => ("pageCapture", Partial),
        "power" => ("power", Partial),
        "printing" => ("printing", Partial),
        "privacy" => ("privacy", Full),
        "scripting" => ("scripting", Full),
        "search" => ("search", Full),
        "sessions" => ("sessions", Full),
        "sidePanel" | "sidebarAction" => ("sidePanel", Partial),
        "storage" => ("storage", Full),
        "tabCapture" => ("tabCapture", Partial),
        "tabGroups" => ("tabGroups", Partial),
        "tabs" => ("tabs", Full),
        "topSites" => ("topSites", Full),
        "tts" => ("tts", Partial),
        "unlimitedStorage" => ("storage.unlimited", Full),
        "webNavigation" => ("webNavigation", Full),
        "webRequest" => ("webRequest", Partial),
        "find" => ("find", Partial),
        "theme" => ("theme", Full),
        "browserSettings" => ("browserSettings", Partial),
        "networkStatus" => ("networkStatus", Partial),
        "userScripts" => ("userScripts", Partial),
        "dns" => ("dns", Partial),
        // Recognised but not available in Burn.st.
        "webRequestBlocking" => ("webRequestBlocking", Unsupported),
        "webRequestFilterResponse" => ("webRequestFilterResponse", Unsupported),
        "webRequestAuthProvider" => ("webRequestAuthProvider", Unsupported),
        "proxy" => ("proxy", Unsupported),
        "debugger" => ("debugger", Unsupported),
        "nativeMessaging" => ("nativeMessaging", Unsupported),
        "identity" | "identity.email" => ("identity", Unsupported),
        "gcm" => ("gcm", Unsupported),
        "printing.printerProvider" | "printerProvider" => ("printerProvider", Unsupported),
        "certificateProvider" => ("certificateProvider", Unsupported),
        "desktopCapture" => ("desktopCapture", Unsupported),
        "vpnProvider" => ("vpnProvider", Unsupported),
        "wallpaper" => ("wallpaper", Unsupported),
        "platformKeys" => ("platformKeys", Unsupported),
        "webAuthenticationProxy" => ("webAuthenticationProxy", Unsupported),
        "readingList" => ("readingList", Unsupported),
        "processes" => ("processes", Unsupported),
        "ttsEngine" => ("ttsEngine", Unsupported),
        "loginState" => ("loginState", Unsupported),
        "contextualIdentities" => ("contextualIdentities", Unsupported),
        "pkcs11" => ("pkcs11", Unsupported),
        "captivePortal" => ("captivePortal", Unsupported),
        "activityLog" => ("activityLog", Unsupported),
        "normandyAddonStudy" => ("normandyAddonStudy", Unsupported),
        "trials" => ("trials", Unsupported),
        "geckoProfiler" => ("geckoProfiler", Unsupported),
        "mozillaAddons" => ("mozillaAddons", Unsupported),
        "telemetry" => ("telemetry", Unsupported),
        "urlbar" => ("urlbar", Unsupported),
        "devtools" => ("devtools", Partial),
        _ => {
            if permission.starts_with("system.") {
                ("system", Unsupported)
            } else if permission.starts_with("enterprise.") {
                ("enterprise", Unsupported)
            } else if permission.starts_with("chromeos") || permission.starts_with("fileSystem") {
                ("platform", Unsupported)
            } else {
                return Option::None;
            }
        }
    };
    Option::Some(PermissionInfo { capability, support })
}

/// Host permission match patterns use a different shape than API permissions.
pub fn is_host_permission(permission: &str) -> bool {
    permission == "<all_urls>" || permission.contains("://")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_permissions() {
        assert_eq!(translate("tabs").unwrap().capability, "tabs");
        assert_eq!(translate("tabs").unwrap().support, Support::Full);
        assert_eq!(translate("webRequestBlocking").unwrap().support, Support::None);
        assert_eq!(translate("menus").unwrap().capability, "menus");
        assert_eq!(translate("system.cpu").unwrap().support, Support::None);
        assert_eq!(translate("somethingUnknown"), None);
        assert!(is_host_permission("https://example.com/*"));
        assert!(!is_host_permission("tabs"));
        assert!(is_host_permission("<all_urls>"));
    }
}
