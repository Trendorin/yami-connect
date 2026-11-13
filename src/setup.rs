// Что ставит `yami-connect install`: файлы, вшитые в бинарь, и вопросы к человеку (yami_px::install).

use yami_px::install::{Asset, Choice, Spec};

const DESKTOP: &str = "[Desktop Entry]
Type=Application
Name=yami-connect
Comment=Your phone and this computer: files, notifications, clipboard, music
Exec=@BIN@
Icon=phone
NoDisplay=true
Terminal=false
";

const SERVICE: &str = "[Unit]
Description=yami-connect: the phone and this computer (the KDE Connect protocol)
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=@BIN@
Restart=on-failure
RestartSec=5

[Install]
WantedBy=graphical-session.target
";

pub const SPEC: Spec = Spec {
    name: "yami-connect",
    version: env!("CARGO_PKG_VERSION"),
    about: ["телефон и компьютер: файлы, уведомления, буфер, музыка (протокол KDE Connect)", "your phone and this computer: files, notifications, clipboard, music (the KDE Connect protocol)", "seu celular e este computador: arquivos, notificações, área de transferência, música (protocolo KDE Connect)"], // i18n-ok
    deps: "openssl 3, wl-clipboard, playerctl, pipewire-pulse (pactl); optional: sshfs (phone files)",
    assets: &[Asset { path: "applications/yami-connect.desktop", body: DESKTOP }],
    choices: &[Choice {
        ask: ["Запускать при входе без шелла yami (служба systemd)?", "Start at login without the yami shell (a systemd user service)?", "Iniciar ao entrar sem o shell do yami (serviço do systemd)?"], // i18n-ok
        assets: &[Asset { path: "systemd/user/yami-connect.service", body: SERVICE }],
        default_app: false,
        note: Some(["включи: systemctl --user enable --now yami-connect", "turn it on: systemctl --user enable --now yami-connect", "ative: systemctl --user enable --now yami-connect"]), // i18n-ok
    }],
};
