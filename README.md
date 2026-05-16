# crapify

Deep-fry your images, and other crimes against pixels.

`crapify` is the evil twin of [`mogrify`](https://imagemagick.org/script/mogrify.php). Same CLI ergonomics as ImageMagick's batch image-transform tool, opposite goal: take a perfectly fine image and make it look like total dogshit. The crapification is pluggable — each transform is a named **crapifier** you can stack, parameterize, and chain into a pipeline.

> **Status:** pre-release. v0.1.0 is in development; nothing on `main` does anything useful yet.

## What it does

The flagship crapifier is `deep-fry`, which reproduces the mid-2010s "this meme has been forwarded so many times it's become a hot mess" aesthetic. The recipe:

1. Re-encode the image to JPEG N times in a row at low quality, so chroma subsampling artifacts compound generation over generation.
2. Push saturation and contrast past where a sane image editor would let you go.
3. Apply unsharp mask to amplify the JPEG block edges into something that looks like it has *teeth*.
4. Add channel-wise Gaussian noise so even the smooth regions look gritty.

Other crapifiers are sketched (xerox-machine simulation, format-rotting through pointless conversions, aspect-ratio mangling), but v0.1.0 ships `deep-fry` only.

## Pipeline grammar

Stages are composed in a single command, separated by `+`. The last two positional arguments are always input and output:

```
crapify deep-fry --quality 0.5 --passes 3 + xerox --passes 5 in.png out.png
```

This is the v1 target syntax. Each crapifier between `+`s gets its own argument parser. A single global `--seed N` derives per-stage seeds hierarchically, so the same seed produces the same output across machines.

## Install

Once v0.1.0 ships:

```
cargo install crapify
```

Until then, build from source:

```
git clone https://github.com/bojanrajkovic/crapify.git
cd crapify
cargo build --release
./target/release/crapify --help
```

Requires Rust 1.95 or later; the pinned toolchain lives in `mise.toml`.

## Why does this exist?

The deep-fried-meme aesthetic was a defining visual of mid-2010s internet culture, and there's no good CLI tool for reproducing it. ImageMagick can do it in four lines of shell, but the *bit* is having a dedicated, lovingly-named binary. A small Rust CLI is also a fine shape for hands-on time with the `image` and `imageproc` crates. And if anyone needs a practical excuse: thumbnailers, OCR, and vision models all have to survive degraded inputs in the wild, and `crapify` is a convenient fuzz/torture input generator. Mostly, though, it's funny, which is enough.

## License

WTFPL. See [`LICENSE`](./LICENSE).
