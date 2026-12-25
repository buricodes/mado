# Mado

Free, open source live wallpapers. Use your own videos and pictures, or find free ones inside the app.

- Plays on the Mac today. Windows and Linux players are not written yet, so the app opens there but shows no wallpaper.
- Remembers what each display shows, and opens quietly when you log in.
- Rests when a window covers the wallpaper or the battery is low.
- Your files stay on your computer. Only the words you search for are sent, to NASA, Wikimedia Commons or Openverse.

## Install it on a Mac

You need macOS 13 or later. It works on Apple and Intel Macs.

Open Terminal, paste this and press Return. Run it again whenever you want the newest version.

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
npm install
MADO_HOME=/tmp/mado-trial npm run app
```

`MADO_HOME` keeps a trial copy in its own folder and leaves your login items and system wallpaper alone.

## Check it

```sh
npx tsc --noEmit -p tsconfig.json
cd src-tauri && cargo test
```

## Where things are

- `src` is the window, in React.
- `src-tauri/src/player` puts wallpapers on the desktop. Each system has its own file.
- `src-tauri/src/library.rs` remembers everything between restarts.
- `src-tauri/src/rest.rs` decides when a wallpaper should rest.
- `src-tauri/src/online.rs` searches and downloads.

The included photos are CC0. Their photographers are listed in `src-tauri/starters/starters.json`.

## Change it

Nobody pushes straight to `main`. Make a branch and open a pull request.

To release a version, change it in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`, merge that, then push a tag such as `v0.2.0`. GitHub builds the download and puts it in a draft release for you to publish.
