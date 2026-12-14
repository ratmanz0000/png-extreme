# PNG Extreme 0.18.1E7

Independent fork of [image-png](https://github.com/image-rs/image-png/tree/2a3f980245e3ae38b82ade96533e7b450e8477bb)
based on the png 0.18.1 crate with the corresponding upstream test fixtures.
Stable x86-64 builds use SSE2 via safe_arch 0.7.4 for selected Sub, Average and Paeth rows. Other targets retain their previous implementations.
The package name and version remain compatible with existing dependents.

- Use a 64-bit table sample to schedule verified Huffman lookahead.
- Adapt the x86-64 RGB Paeth predictor to repeated neighboring pixels.
- Account for fragmented DEFLATE matches in Adler-32 checksums.
- Expand long DEFLATE matches in a [modified fdeflate 0.3.7](vendor/fdeflate/README.md).
- Fuse Up reconstruction with scratch copies and skip redundant work on repeated lines.
- Borrow reconstructed rows directly when no pixel conversion is needed.
- Skip indirect copy dispatch on matching full-frame output.
- Bound scanline buffer growth and reject short read_row buffers.
- Decode static previews and crops, including Adam7, into caller storage.

```toml
[patch.crates-io]
png = { git = "https://github.com/ratmanz0000/png-extreme.git", tag = "v0.18.1E7" }
```

Use Decoder::read_preview(width, height, out) or
Decoder::read_scaled_region((x, y, w, h), (width, height), out).
Both expand palette, low-depth and transparency data, honor STRIP_16 and
use nearest pixel centers. They still inflate the stream sequentially.
No upscaling or animation in these methods. Use next_frame for APNG.
For 16K grayscale at 8 bits a 1024-square preview needs 1 MiB of output
instead of 256 MiB. These sizes exclude codec buffers and compressed input.

## Parallel decoding

On native multicore machines, next_frame may run inflation and filtering
concurrently on large, non-interlaced, static images with unchanged pixel
representation. Use next_frame_serial for explicit single-threaded decoding.
Row readers, previews and APNG retain the previous execution model.

For independent inputs use `decode_batch(&mut jobs, max_threads)` with
`DecodeJob::new(encoded_bytes, &mut pixels)`. Each job has its own
transformations and limits. Allocate output for the chosen transformation
before calling. Results contain first-frame metadata or individual errors
in input order. Discard the output of failed jobs. Specify 0 for automatic
selection or 1 to run sequentially. WebAssembly uses sequential decoding.
No background worker remains after the call.

Run `cargo test --release --locked -- --include-ignored --test-threads=1`
for PNG and `cargo test --release --locked --manifest-path vendor/fdeflate/Cargo.toml` for the inflater. See [benchmarks](BENCHMARKS.md) for gains and regressions.

Code licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE).
Test images retain their original terms, including [benchmark credits](tests/benches/README.md)
and the PngSuite notices under tests/pngsuite. CHANGES.md records upstream history.
