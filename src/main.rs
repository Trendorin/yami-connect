// yami-connect — телефон и этот компьютер в одной сети по протоколу KDE Connect, без самого KDE
// Connect: на телефон ставится обычное приложение KDE Connect, здесь — эта служба. Файлы в обе
// стороны, уведомления телефона с ответом, буфер обмена, музыка (пульт в обе стороны), заряд и
// сигнал, звонки, «найти телефон», команды с телефона, файлы телефона (sshfs). Работает сама по
// себе; шелл yami рисует её в баре, во всплывашке, виджете и вкладке настроек.
//
//   yami-connect               служба (одна на сеанс)
//   yami-connect status | pair | send FILE… | ring | …   команды службе (help)

mod cfg;
mod hub;
mod i18n;
mod ipc;
mod lan;
mod link;
mod media;
mod notes;
mod notify;
mod plug;
mod proto;
mod setup;
mod share;
mod ssl;
mod trust;

use serde_json::{json, Value};
use std::time::Duration;

pub use i18n::tr;

const HELP: &str = "yami-connect                         run the service (one per session; the yami shell starts it)
yami-connect status [--json]         this computer, devices, battery, what plays, transfers
yami-connect pair [DEVICE]           ask a device to pair (the code must match on both screens)
yami-connect accept | reject [DEVICE]   answer a pairing request
yami-connect unpair [DEVICE]         forget a device
yami-connect send FILE… [--to DEVICE]   send files
yami-connect text TEXT [--to DEVICE]    send text (a link opens on the phone)
yami-connect clip [DEVICE]           this clipboard to the phone
yami-connect ring [DEVICE]           make the phone ring, even when silent
yami-connect ping [TEXT] [--to DEVICE]   a message, or just «ping!»
yami-connect browse [DEVICE]         the phone's files in the file manager (needs sshfs)
yami-connect media play-pause|next|previous|player [DEVICE]
yami-connect connect ADDRESS         reach a device by its address when it is not found by itself
yami-connect reload | quit
yami-connect install | uninstall | deps

DEVICE: a name, part of it or the id; none: the first paired one.
On the phone: the KDE Connect app (F-Droid, Google Play), the same network.
settings: ~/.config/yami/connect.json; keys and paired devices: ~/.local/share/yami/connect";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(c) = yami_px::install::dispatch(&setup::SPEC, &args) {
        std::process::exit(c);
    }
    i18n::set(&yami_px::look::Look::load("connect").lang);
    let Some(cmd) = args.first().map(String::as_str) else { std::process::exit(hub::run()) };
    let code = match cmd {
        "run" | "--service" => hub::run(),
        "-h" | "--help" | "help" => {
            println!("{HELP}");
            0
        }
        "--version" => {
            println!("yami-connect {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "status" => status(args.iter().any(|a| a == "--json")),
        _ => command(cmd, &args[1..]),
    };
    std::process::exit(code);
}

/// служба не запущена — завести её и дождаться сокета
fn ensure_running() -> bool {
    if ipc::call(&json!({"cmd": "ping"})).is_some() {
        return true;
    }
    let Ok(me) = std::env::current_exe() else { return false };
    if plug::spawn_keep(std::process::Command::new(me).arg("run")).is_none() {
        return false;
    }
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(100));
        if ipc::call(&json!({"cmd": "ping"})).is_some() {
            return true;
        }
    }
    false
}

fn call(cmd: Value) -> i32 {
    if !ensure_running() {
        eprintln!("yami-connect: {}", tr("служба не запустилась (yami-connect run покажет почему)"));
        return 1;
    }
    match ipc::call(&cmd) {
        Some(a) if a["ok"].as_bool() == Some(true) => 0,
        Some(a) => {
            eprintln!("yami-connect: {}", a["error"].as_str().unwrap_or("?"));
            1
        }
        None => {
            eprintln!("yami-connect: {}", tr("служба не ответила"));
            1
        }
    }
}

fn command(cmd: &str, rest: &[String]) -> i32 {
    // --to DEVICE в любом месте; остальное — по команде
    let mut dev = String::new();
    let mut words = vec![];
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        if a == "--to" {
            dev = it.next().cloned().unwrap_or_default();
        } else {
            words.push(a.clone());
        }
    }
    let first = words.first().cloned().unwrap_or_default();
    let target = if dev.is_empty() { first.clone() } else { dev.clone() };
    let v = match cmd {
        "pair" | "accept" | "reject" | "unpair" | "ring" | "clip" | "browse" | "unmount" => json!({"cmd": cmd, "dev": target}),
        "ping" => json!({"cmd": "poke", "dev": dev, "text": words.join(" ")}),
        "send" => {
            let files: Vec<String> = words.iter().map(|f| std::fs::canonicalize(f).map(|p| p.display().to_string()).unwrap_or_else(|_| f.clone())).collect();
            if files.is_empty() {
                eprintln!("yami-connect send FILE… [--to DEVICE]");
                return 2;
            }
            json!({"cmd": "send", "dev": dev, "files": files})
        }
        "text" => json!({"cmd": "text", "dev": dev, "text": words.join(" ")}),
        "media" => json!({"cmd": "media", "action": first, "dev": if dev.is_empty() { words.get(1).cloned().unwrap_or_default() } else { dev.clone() }}),
        "connect" => json!({"cmd": "connect", "addr": first}),
        // перечитать или выйти — только у запущенной службы
        "reload" | "quit" | "announce" => {
            if ipc::call(&json!({"cmd": "ping"})).is_none() {
                return 0;
            }
            json!({"cmd": cmd})
        }
        _ => {
            eprintln!("yami-connect: {}: {cmd}\n\n{HELP}", tr("неизвестная команда"));
            return 2;
        }
    };
    call(v)
}

fn status(raw: bool) -> i32 {
    let Some(a) = ipc::call(&json!({"cmd": "state"})) else {
        eprintln!("yami-connect: {}", tr("служба не запущена: yami-connect run"));
        return 1;
    };
    let s = &a["state"];
    if raw {
        println!("{s}");
        return 0;
    }
    // всё, что пришло с телефона, — без управляющих знаков: это печать в терминал
    let q = |v: &Value| v.as_str().unwrap_or("").chars().filter(|c| !c.is_control()).collect::<String>();
    println!("{} · id {} · TCP {}", q(&s["name"]), q(&s["id"]), s["port"]);
    let devs = s["devices"].as_array().cloned().unwrap_or_default();
    if devs.is_empty() {
        println!("  {}", tr("никого: открой KDE Connect на телефоне в этой же сети"));
    }
    for d in devs {
        let code = q(&d["code"]);
        let state = if d["pairing"] == "incoming" {
            tf!("просит сопряжения, код {}", "asks to pair, code {}", "pede pareamento, código {}", &code)
        } else if d["pairing"] == "asked" {
            tf!("ждём ответа, код {}", "waiting for an answer, code {}", "aguardando resposta, código {}", &code)
        } else if d["paired"] == true && d["online"] == true {
            tr("на связи").to_string()
        } else if d["paired"] == true {
            tr("сопряжён, не на связи").to_string()
        } else {
            tr("рядом, не сопряжён").to_string()
        };
        let mut line = format!("  {} ({}) · {state}", q(&d["name"]), q(&d["type"]));
        if let Some(b) = d["battery"].as_object() {
            line += &format!(" · {}%{}", b["charge"], if b["charging"] == true { "+" } else { "" });
        }
        if let Some(m) = d["media"].as_object() {
            if !m["title"].as_str().unwrap_or("").is_empty() {
                line += &format!(" · ♪ {} — {}", q(&m["artist"]), q(&m["title"]));
            }
        }
        println!("{line}");
    }
    if let Some(f) = s["firewall"].as_str() {
        println!("\n  {}\n  {f}", tr("файрвол закрывает порты 1714–1764: телефон не достучится. Открой их:"));
    }
    for x in s["transfers"].as_array().cloned().unwrap_or_default() {
        println!("  {} {} {}/{} {}", if x["incoming"] == true { "↓" } else { "↑" }, q(&x["name"]), x["done"], x["total"], q(&x["state"]));
    }
    0
}
