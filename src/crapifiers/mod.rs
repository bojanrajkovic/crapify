// Per-crapifier modules. The `mod` declarations below are load-bearing: they're
// what causes each crapifier's `inventory::submit!` linker section to be pulled
// into the final binary, which `registry()` then iterates over.
pub mod deep_fry;
pub mod palettecrush;
pub mod xerox;
