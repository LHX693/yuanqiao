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

/// 鎖定的服務器。寫入 `OVERWRITE_SETTINGS`（優先級最高的一層）：
/// 本機配置文件裡已有的舊服務器設置不會生效，用戶也改不了（`is_option_can_save` 會丟棄）。
const DEFAULTS: &[(&str, &str)] = &[
    ("custom-rendezvous-server", "144.225.45.12"),
    ("relay-server", "144.225.45.12"),
    ("api-server", "https://api.auscheelabs.co"),
    ("key", "V7j7buvcpXPgEa9FvZI0GIes+1Gb98oRnUyNV9RouZo="),
];

pub fn apply_default_settings() {
    {
        let mut o = config::OVERWRITE_SETTINGS.write().unwrap();
        for (k, v) in DEFAULTS {
            o.insert((*k).to_owned(), (*v).to_owned());
        }
    }
    // 服務器已鎖定，隱藏「ID/中轉服務器」設置入口，免得用戶改了以為生效。
    config::BUILTIN_SETTINGS
        .write()
        .unwrap()
        .insert("hide-server-settings".to_owned(), "Y".to_owned());
}

#[cfg(test)]
mod tests {
    #[test]
    fn servers_are_locked() {
        use hbb_common::config::Config;
        super::apply_default_settings();
        assert_eq!(Config::get_option("custom-rendezvous-server"), "144.225.45.12");
        assert_eq!(Config::get_option("key"), "V7j7buvcpXPgEa9FvZI0GIes+1Gb98oRnUyNV9RouZo=");
        // 用戶設置不能覆蓋
        Config::set_option("custom-rendezvous-server".to_owned(), "rs-ny.rustdesk.com".to_owned());
        assert_eq!(Config::get_option("custom-rendezvous-server"), "144.225.45.12");
    }
}
