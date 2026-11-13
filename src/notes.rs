// Уведомления телефона здесь: показываются уведомлением рабочего стола (значок приложения приходит
// отдельной передачей и кладётся в кеш по своему хешу), отвечать можно прямо из уведомления, кнопки
// приложения работают, закрыть — значит смахнуть и на телефоне. Список — во всплывашке шелла.

use crate::hub::{Ev, Hub, PhoneNote, Shown};
use crate::link;
use crate::notify::Note;
use crate::proto::Packet;
use crate::tr;
use serde_json::json;
use std::path::PathBuf;

/// сколько уведомлений телефона держать
const KEEP: usize = 50;

fn icons_dir() -> PathBuf {
    yami_px::paths::cache_dir().join("yami/connect/icons")
}

impl Hub {
    pub fn on_note(&mut self, id: &str, p: Packet) {
        let key = p.str("id").to_string();
        if key.is_empty() {
            return;
        }
        if p.bool("isCancel") {
            if let Some(d) = self.devs.get_mut(id) {
                if let Some(i) = d.notes.iter().position(|n| n.key == key) {
                    let n = d.notes.remove(i);
                    self.nt.close(n.shown);
                    self.shown.remove(&n.shown);
                }
            }
            self.dirty = true;
            return;
        }
        if !self.cfg.notifications {
            return;
        }
        let app = p.str("appName").to_string();
        if self.cfg.mute_apps.iter().any(|m| m.eq_ignore_ascii_case(&app)) {
            return;
        }
        let title = p.str("title").to_string();
        let text = if p.str("text").is_empty() { p.str("ticker").to_string() } else { p.str("text").to_string() };
        if title.is_empty() && text.is_empty() {
            return;
        }
        let actions = p.strings("actions");
        let note = PhoneNote {
            key: key.clone(),
            app,
            title,
            text,
            time: p.int("time").map(|t| t / 1000).unwrap_or_else(crate::hub::now_s),
            reply: p.str("requestReplyId").to_string(),
            actions,
            clearable: p.bool("isClearable"),
            icon: None,
            shown: 0,
        };
        let silent = p.bool("silent");
        let hash: String = p.str("payloadHash").chars().filter(|c| c.is_ascii_alphanumeric()).take(64).collect();
        let Some(d) = self.devs.get_mut(id) else { return };
        let old_shown = d.notes.iter().position(|n| n.key == key).map(|i| d.notes.remove(i)).map(|n| (n.shown, n.icon)).unwrap_or((0, None));
        let mut note = note;
        note.shown = old_shown.0;
        note.icon = old_shown.1;
        // значок: уже в кеше — сразу, иначе забрать передачу и показать, когда придёт
        let cached = (!hash.is_empty()).then(|| icons_dir().join(format!("{hash}.png"))).filter(|p| p.exists());
        if cached.is_some() {
            note.icon = cached;
        }
        let fetch = note.icon.is_none() && !hash.is_empty() && p.port.is_some() && p.size.is_some_and(|s| s > 0 && s < 2 << 20);
        d.notes.push(note);
        if d.notes.len() > KEEP {
            let old = d.notes.remove(0);
            self.nt.close(old.shown);
        }
        self.dirty = true;
        if fetch {
            let (Some(addr), Some(cert)) = (d.addr, d.cert.clone()) else { return };
            let (ctx, tx, dev, port, size) = (self.ctx.clone(), self.tx.clone(), id.to_string(), p.port.unwrap_or(0), p.size.unwrap_or(0));
            let to = icons_dir().join(format!("{hash}.png"));
            let k = key.clone();
            std::thread::spawn(move || {
                let _ = std::fs::create_dir_all(icons_dir());
                let mut buf = Vec::new();
                let ok = link::recv_into(&ctx, addr, port, &cert, size, &mut buf, &Default::default(), &|_| {}).is_ok() && std::fs::write(&to, &buf).is_ok();
                let _ = tx.send(Ev::Icon(dev, k, ok.then_some(to)));
            });
            if !silent {
                return;
            }
        }
        if !silent {
            self.show_note(id, &key);
        }
    }

    pub fn note_icon(&mut self, id: &str, key: &str, path: Option<PathBuf>) {
        let Some(n) = self.devs.get_mut(id).and_then(|d| d.notes.iter_mut().find(|n| n.key == key)) else { return };
        n.icon = path;
        self.dirty = true;
        self.show_note(id, key);
    }

    /// показать уведомление телефона здесь (или обновить показанное)
    fn show_note(&mut self, id: &str, key: &str) {
        let Some(d) = self.devs.get(id) else { return };
        let Some(n) = d.notes.iter().find(|n| n.key == key) else { return };
        let app = if n.app.is_empty() { d.name.clone() } else { format!("{} · {}", n.app, d.name) };
        let actions: Vec<(String, String)> = n.actions.iter().map(|a| (format!("a:{a}"), a.clone())).collect();
        let summary = if n.title.is_empty() { n.app.clone() } else { n.title.clone() };
        let shown = self.nt.show(&Note {
            app: &app,
            summary: &summary,
            body: &n.text,
            actions,
            reply: (!n.reply.is_empty()).then(|| tr("ответить…").to_string()),
            image: n.icon.as_ref().map(|p| p.display().to_string()),
            replaces: n.shown,
            ..Note::default()
        });
        self.shown.insert(shown, Shown::Phone(id.to_string(), key.to_string()));
        if let Some(n) = self.devs.get_mut(id).and_then(|d| d.notes.iter_mut().find(|n| n.key == key)) {
            n.shown = shown;
        }
    }

    pub fn note_reply(&mut self, id: &str, key: &str, text: &str) {
        let Some(d) = self.devs.get(id) else { return };
        let Some(n) = d.notes.iter().find(|n| n.key == key) else { return };
        if n.reply.is_empty() || text.trim().is_empty() {
            return;
        }
        d.send(&Packet::new("kdeconnect.notification.reply", json!({"requestReplyId": n.reply, "message": text})));
    }

    pub fn note_action(&mut self, id: &str, key: &str, action: &str) {
        if let Some(d) = self.devs.get(id) {
            d.send(&Packet::new("kdeconnect.notification.action", json!({"key": key, "action": action})));
        }
    }

    /// смахнуть: здесь и на телефоне
    pub fn note_dismiss(&mut self, id: &str, key: &str) {
        let Some(d) = self.devs.get_mut(id) else { return };
        let Some(i) = d.notes.iter().position(|n| n.key == key) else { return };
        let n = d.notes.remove(i);
        if n.clearable {
            d.send(&Packet::new("kdeconnect.notification.request", json!({"cancel": key})));
        }
        self.nt.close(n.shown);
        self.shown.remove(&n.shown);
        self.dirty = true;
    }
}
