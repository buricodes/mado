# Changing Mado

Nobody pushes straight to `main`. Make a branch, run the checks below and open a pull request. GitHub runs the same checks.

```sh
npm run check
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Structure

- Organise by feature, not by file type. Each folder does one job and shows a small public side.
- Dependencies go one way: the window, then the rules, then the data. No circles.
- Keep the rules apart from React, Tauri, macOS and web services, so they can be tested alone.

## Components

- One clear purpose each. Fetching and showing are separate.
- Build from small parts instead of adding on and off options.
- Keep state next to where it is used. Don't store what you can work out.

## Reading

- No comments anywhere. If code needs explaining, rename it or split it.
- Look again at any function over about 40 lines and any file over about 300.
- Return early. Names say what a thing is.
- The formatters settle style, so nobody argues about it.

`src-tauri/lockscreen` is the exception on file length. It comes from [Phosphene](https://github.com/kageroumado/phosphene) and keeps its shape so updates from there stay easy to bring in.

## Safety

- Strict types. Check anything that comes from outside: files, web answers, dropped things.
- Never swallow an error silently. Show it, or write it to the log.
- No secrets or settings in the code.
- Test the rules and the journeys people rely on.

## Rewriting

- Write down what the old code does in tests first.
- Move one piece at a time and keep the app working.
- Don't add features during a rewrite, and don't make something general until it is needed twice.
