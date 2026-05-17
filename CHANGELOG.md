# Changelog

All notable changes to `crapify` are recorded here. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## v0.1.0

_Released 2026-05-17._

First public release. `crapify` is a CLI that does the opposite of every other image tool: it takes a fine image and makes it look like dogshit on purpose. v0.1.0 ships one crapifier — `deep-fry` — plus the pipeline runner that future crapifiers will plug into.

### Highlights

- **`deep-fry`** — the mid-2010s "this meme has been forwarded so many times" aesthetic: low-quality JPEG passes, boosted saturation/contrast, sharpened edges, sprinkled grain.
- **Five doneness presets** — `raw`, `pan-seared`, `chicken-fried`, `deep-fried` (default), `forwarded-by-your-dad`. Override any individual knob alongside `--preset` to mix-and-match.
- **Pipeline grammar** — stages separated by `+` (`crapify deep-fry + xerox in.png out.png`). Only `deep-fry` ships, but the runner is multi-stage-ready.
- **Single static Rust binary** — `cargo install crapify` or grab a prebuilt archive from the GitHub Release.

Full docs: `crapify --help` / `crapify deep-fry --help`.
