// Настройки yami-connect: ~/.config/yami/connect.json. Шелл правит его во вкладке «телефон» и просит
// службу перечитать (`yami-connect reload`); руками — тоже можно, служба заметит при следующем чтении.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use yami_px::paths;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Cfg {
    /// служба включена (выключатель во вкладке шелла: выключенная выходит сразу)
    pub enabled: bool,
    /// как этот компьютер виден на телефоне; пусто — имя хоста
    pub name: String,
    /// куда класть присланное; пусто — «Загрузки»
    pub download_dir: String,
    /// открыть присланный файл сразу, если телефон так попросил
    pub open_received: bool,
    /// уведомления телефона здесь, с ответом и кнопками
    pub notifications: bool,
    /// приложения, чьи уведомления не показывать (имя приложения, как его шлёт телефон)
    pub mute_apps: Vec<String>,
    /// буфер обмена: с телефона сюда и отсюда на телефон
    pub clip_in: bool,
    pub clip_out: bool,
    /// звонок: показать, кто звонит, и поставить музыку на паузу
    pub calls: bool,
    pub pause_on_call: bool,
    /// телефон управляет здешней музыкой и громкостью
    pub media_remote: bool,
    pub volume_remote: bool,
    /// найти этот компьютер с телефона: громкий звук
    pub find_me: bool,
    /// заряд ноутбука — на телефон
    pub send_battery: bool,
    /// предупредить, когда у телефона мало заряда (процентов; 0 — молчать)
    pub low_battery: u8,
    /// команды, которые можно запустить с телефона: имя и строка для sh -c
    pub commands: Vec<Command>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Command {
    pub name: String,
    pub command: String,
}

impl Default for Cfg {
    fn default() -> Cfg {
        Cfg {
            enabled: true,
            name: String::new(),
            download_dir: String::new(),
            open_received: false,
            notifications: true,
            mute_apps: vec![],
            clip_in: true,
            clip_out: false,
            calls: true,
            pause_on_call: true,
            media_remote: true,
            volume_remote: true,
            find_me: true,
            send_battery: true,
            low_battery: 15,
            commands: vec![
                Command { name: "lock the screen".into(), command: "loginctl lock-session".into() },
                Command { name: "suspend".into(), command: "systemctl suspend".into() },
            ],
        }
    }
}

pub fn path() -> PathBuf {
    paths::module_settings("connect")
}

impl Cfg {
    pub fn load() -> Cfg {
        std::fs::read_to_string(path()).ok().map(|t| paths::lenient_json(&t)).unwrap_or_default()
    }

    /// имя для телефона: своё или хоста
    pub fn device_name(&self) -> String {
        let n = crate::proto::clean_name(self.name.trim());
        if !n.is_empty() {
            return n;
        }
        let host = std::fs::read_to_string("/etc/hostname").ok().map(|h| h.trim().to_string()).filter(|h| !h.is_empty()).or_else(|| std::env::var("HOSTNAME").ok());
        let n = crate::proto::clean_name(&host.unwrap_or_default());
        if n.is_empty() {
            "yami".into()
        } else {
            n
        }
    }

    pub fn downloads(&self) -> PathBuf {
        let d = self.download_dir.trim();
        if d.is_empty() {
            paths::xdg_dir("DOWNLOAD").unwrap_or_else(|| paths::home().join("Downloads"))
        } else {
            paths::expand(d)
        }
    }
}

/// ноутбук ли это: у ноутбука есть батарея (на телефоне — свой значок)
pub fn device_type() -> &'static str {
    let laptop = std::fs::read_dir("/sys/class/power_supply").map(|d| d.flatten().any(|e| e.file_name().to_string_lossy().starts_with("BAT"))).unwrap_or(false);
    if laptop {
        "laptop"
    } else {
        "desktop"
    }
}
