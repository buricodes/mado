# Mado

Free, open source live wallpapers. Use your own videos and pictures, or find free ones inside the app.

- Plays on the Mac today. Windows and Linux players are not written yet, so the app opens there but shows no wallpaper.
- Every screen can have its own wallpaper, position and timetable, and so can every Lock Screen. Or set them all at once.
- Moves on the Lock Screen too, on macOS 26 or later. Older versions show a still.
- Remembers what each display shows, and opens quietly when you log in.
- Rests when a window covers the wallpaper or the battery is low.
- Tells you when there is a new version and installs it in one click, on the Mac.
- Your files stay on your computer. Only the words you search for, and the ready made topics in Explore, are sent, to NASA, Wikimedia Commons or Openverse. Once a day Mado asks GitHub for the newest version, and you can turn that off in Settings.

## Install it on a Mac

You need macOS 13 or later. It works on Apple and Intel Macs.

Open Terminal, paste this and press Return. Version 0.1.0 can't update itself, so run it once more if you have that one.

```sh
curl -fsSL https://raw.githubusercontent.com/buricodes/mado/main/install.sh | sh
```

Or do it by hand:

1. Download [Mado.dmg](https://github.com/buricodes/mado/releases/latest/download/Mado.dmg).
2. Open it and drag Mado into Applications.
3. Open Mado. The first time, macOS says it can't check the app, because Mado isn't signed with a paid Apple developer account. Click **Done**.
4. Go to **System Settings**, then **Privacy & Security**, scroll down and click **Open Anyway** next to Mado. You only do this once for each version you download.

Mado opens when you log in and uses a still from your wallpaper as the system wallpaper. You can change both in Settings.

## Build it yourself

You need Node 22 and Rust.

```sh
npm ci
MADO_HOME=/tmp/mado-trial npm run app
```

`MADO_HOME` keeps a trial copy in its own folder and leaves your login items and system wallpaper alone.

The first `npm run package` also builds the Lock Screen part, which needs macOS 26 and Xcode 26.

## Where things are

- `src` is the window, in React, with a folder for each part: `home`, `explore`, `yours`, `add`, `screens`, `lockscreen`, `settings`, `welcome`.
- `src-tauri/src/library` remembers everything between restarts.
- `src-tauri/src/player` puts wallpapers on the desktop. Each system has its own.
- `src-tauri/src/lock_screen` prepares the Lock Screen, and `src-tauri/maker` draws its videos.
- `src-tauri/lockscreen` is the macOS wallpaper extension, based on [Phosphene](https://github.com/kageroumado/phosphene) (MIT).
- `src-tauri/src/online` searches and downloads.
- `src-tauri/src/update` finds and installs new versions.

The included photos are CC0. Their photographers are listed in `src-tauri/starters/starters.json`.

## Change it

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. Nobody pushes straight to `main`. Make a branch and open a pull request.

To release a version, change it in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`, merge that, then push a tag such as `v0.2.0`. GitHub builds the download and puts it in a draft release for you to publish.
