# yami-connect

English · [Русский](README.ru.md)

Your phone and this computer on one network, through the protocol of [KDE Connect](https://kdeconnect.kde.org):
on the phone the KDE Connect app (F-Droid, Google Play), here one small service. Nothing of KDE or Qt goes on
this computer.

![the phone in the yami shell](.github/assets/phone.png)

- **Files** both ways: from the phone they land in Downloads (never over another file); from here
  `yami-connect send FILE…` or the popup of the yami shell.
- **Notifications** of the phone show here, with a reply field (when your notification server can) and
  the app's buttons; closing one here clears it on the phone too.
- **Clipboard**: copy on the phone, paste here; with `clipOut` the other way too.
- **Music** both ways: the phone's player here (back, play, next) and the phone as a remote for this
  computer's players and volume.
- **Battery and signal** of the phone, a warning when it runs low; a call shows who is calling and pauses
  the music.
- **Find the phone**: it rings even when silent; «find my device» on the phone plays a sound here.
- **The phone's files** in the file manager (sshfs), **commands** you allow (lock, suspend…) runnable
  from the phone.

Everything goes over your own network, encrypted (TLS with a certificate on both sides), and only with
paired devices: pairing shows the same code on both screens. What the phone sends never runs here: a
received file opens by itself only when you allow it and it is a picture, video, music or a PDF, a link only
when it is http(s), and only the commands you listed run. All the protections:
[SECURITY.md](https://github.com/Trendorin/yami/blob/main/docs/SECURITY.md#surfaces). The service sleeps
when nothing happens and takes a few megabytes.

## Install

One file from the [releases](https://github.com/Trendorin/yami/releases) (or `cargo build --release`):

```sh
./yami-connect install        # asks first; --yes to skip the questions
yami-connect                  # the service (the yami shell starts it by itself)
```

It needs OpenSSL 3 (`libssl.so.3`, on every current distribution), `wl-clipboard`, `playerctl` and
`pactl`; `sshfs` for the phone's files. The phone reaches UDP 1716 and TCP 1716–1764: open them when a
firewall is on (`sudo ufw allow 1714:1764/udp && sudo ufw allow 1714:1764/tcp`, or
`sudo firewall-cmd --permanent --add-service=kdeconnect && sudo firewall-cmd --reload`).

## Use

```sh
yami-connect status           # devices, battery, what plays, transfers
yami-connect pair             # ask the phone to pair; accept or reject a request from it
yami-connect send photo.jpg   # files to the phone
yami-connect ring             # find the phone
yami-connect help             # every command
```

In the yami shell: the bar module `phone`, its popup, the `phone` widget and settings → phone.

## Settings

`~/.config/yami/connect.json` (settings → phone in the yami shell): the name on the phone, the download
folder, which parts are on (notifications, clipboard both ways, calls, the remote, find me, the laptop's
battery), apps whose notifications stay on the phone and the commands the phone may run. Every key:
[docs/CONFIG.md](https://github.com/Trendorin/yami/blob/main/docs/CONFIG.md#yami-connect). The keys and
the paired devices are in `~/.local/share/yami/connect` (0700).

## License

MIT. KDE Connect is a KDE project; yami-connect is a separate program that speaks its protocol.
