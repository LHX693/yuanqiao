//! 遠橋（YuanQiao）品牌定制。
//!
//! 內部 `APP_NAME` 保持 "RustDesk"：它決定配置目錄、Windows 服務名、IPC 路徑和安裝路徑，
//! 且上游要求只含字母數字和連字符。這裡只改界面顯示名和默認服務器。

use hbb_common::config;

/// 關閉上游更新檢查：它會連 api.rustdesk.com 並引導安裝官方原版，
/// 用戶會因此丟失遠橋的默認服務器和品牌。以後有自己的更新服務器再打開。
pub const DISABLE_UPSTREAM_UPDATE: bool = true;

/// 源碼地址（AGPL-3.0 要求向用戶提供源碼）。
pub const SOURCE_URL: &str = "https://github.com/LHX693/yuanqiao";

/// 界面上顯示的產品名。
pub const DISPLAY_NAME: &str = "遠橋";

/// 默認服務器。寫入 `DEFAULT_SETTINGS`（上游給定制客戶端用的默認層），
/// 用戶仍可在「設置 → 網絡」裡改；自定義 custom.txt 仍可覆蓋。
const DEFAULTS: &[(&str, &str)] = &[
    ("custom-rendezvous-server", "144.225.45.12"),
    ("relay-server", "144.225.45.12"),
    ("api-server", "https://api.auscheelabs.co"),
    ("key", "V7j7buvcpXPgEa9FvZI0GIes+1Gb98oRnUyNV9RouZo="),
];

pub fn apply_default_settings() {
    let mut d = config::DEFAULT_SETTINGS.write().unwrap();
    for (k, v) in DEFAULTS {
        d.entry((*k).to_owned()).or_insert_with(|| (*v).to_owned());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn defaults_are_applied() {
        super::apply_default_settings();
        let d = hbb_common::config::DEFAULT_SETTINGS.read().unwrap();
        assert_eq!(d.get("custom-rendezvous-server").map(String::as_str), Some("144.225.45.12"));
        assert_eq!(d.get("key").map(String::as_str), Some("V7j7buvcpXPgEa9FvZI0GIes+1Gb98oRnUyNV9RouZo="));
    }
}
