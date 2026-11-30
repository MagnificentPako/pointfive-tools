# PointFive Tools

A fork of [BPL-v2/tools](https://github.com/BPL-v2/tools) for BPL PointFive. It only does **Guild Stash Logs**: it reads your guild's stash history from pathofexile.com and uploads it to the PointFive backend, which turns it into your Team's Holdings.

Characters, invites and auto-update from the original were removed.

## Using it

1. Install a release from the Releases page and start it.
2. **Credentials → Sign in with Discord.** Your browser opens; use the same Discord account as on the PointFive site. The app keeps the sign-in in your system keychain and renews it itself, so a continuous run does not expire.
3. Enter your **PoE Session ID** (the app walks you through it; it only goes to pathofexile.com).
4. Open **Guild Stash Logs** and choose **Run Once** or **Run Continuously** (every 5 minutes).

You must be a **Team Leader** of your PointFive Team. Your guild is registered to that Team on the first run.

## Building

Needs Node.js, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
POINTFIVE_SUPABASE_KEY=<publishable key> npm run tauri dev
```

`POINTFIVE_SUPABASE_URL` / `POINTFIVE_SUPABASE_KEY` are read at build time. The URL defaults to the PointFive playtest project; the key has no default, so a build without it cannot sign in. For a local Supabase stack use `POINTFIVE_SUPABASE_URL=http://127.0.0.1:54321` and the key from `supabase status`. Releases take both from the repository variables of the same names.

The Supabase project must have the Discord provider on and allow `http://127.0.0.1:*/callback` as a redirect URL (set in `supabase/config.toml` of the PointFive repo; hosted projects need it in the dashboard under Authentication, URL Configuration).

```bash
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

## Releasing

Push a version tag and GitHub Actions builds installers for Windows, Linux and macOS (Intel and Apple Silicon) and attaches them to a release on this repository:

```bash
./release.sh v0.1.0
```

Team Leaders download their installer from the Releases page. Builds read the Supabase URL and publishable key from this repository's Actions variables `POINTFIVE_SUPABASE_URL` and `POINTFIVE_SUPABASE_KEY`; the build fails early if the key is missing. Installers are unsigned, so Windows SmartScreen and macOS Gatekeeper warn on first start.

## Backend

Talks to the `bpl` Edge Function of the PointFive repo (`<supabase url>/functions/v1/bpl`), which serves the same three endpoints the original app used.
