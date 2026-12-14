# Extreme 0.18.1E4

This release changes the DEFLATE literal loop. Fixed blocks enable lookahead.
Dynamic blocks sample 111 table slots with stride 37 and enable it if at least
40 slots represent eight-bit literal entries. This is a heuristic. The third
lookup may start at bit 16 only if the first two verified widths sum to 16.
Otherwise the decoder uses the actual offset. The stream format is unchanged.

[Variant screening](variants.csv) rotates E3, conditional loads (lazy),
incremental shifts (shift), unconditional prediction (spec) and block-selected
prediction (adapt) on 16 images for ten rounds after two warmups.
Always predicting was slower by 0.2% at the median of file medians.
The release uses the adaptive version. These measurements do not isolate
the effect of each optimization from changes in machine code layout.

[Validation data](huffman.csv) uses benches/huffman.rs. Timings cover reader
setup, next_frame and finish on in-memory inputs, excluding output allocation
and file I/O. Two warmup pairs, then 20 alternating pairs per file. Batches
contain 1 to 40 frames. The last frame of each batch is compared byte for
byte with E3. Negative time changes mean faster. The first run compares
rustc -O E3 to Cargo release E4. The matched run uses rustc -O for both.
The additional matched PngSuite run covers 30 bas* files. Median per-file
changes were -2.2%, -1.5% and -0.3% respectively. One Windows machine,
no CPU frequency pinning. Small differences may be noise.

| File | First run | Matched | PngSuite |
|---|---:|---:|---:|
| synthetic.png | -13.24% | -14.26% |  |
| Exoplanet_Phase_Curve_(Diagram)_indexed_gimp.png | -7.59% | -1.84% |  |
| Exoplanet_Phase_Curve_(Diagram).png | -1.86% | +4.12% |  |
| Fantasy_Digital_Painting.png | +0.70% | +5.54% |  |
| kodim02.png | +0.09% | -1.33% |  |
| kodim07.png | +1.42% | -0.53% |  |
| kodim17.png | -0.78% | -0.66% |  |
| kodim23.png | -2.35% | -2.26% |  |
| Lohengrin_-_Illustrated_Sporting_and_Dramatic_News.png | -5.14% | -9.11% |  |
| lorem_ipsum_oxipng.png | +3.93% | -2.85% |  |
| lorem_ipsum_screenshot.png | -3.44% | -9.96% |  |
| paletted-zune.png | +1.49% | -1.12% |  |
| tango-icon-address-book-new-128-rsvg-convert.png | -4.08% | -6.27% |  |
| tango-icon-address-book-new-16.png | -2.02% | -0.45% |  |
| tango-icon-address-book-new-32.png | -3.49% | -1.68% |  |
| Transparency.png | -3.29% | -0.94% |  |
| basi0g01.png |  |  | -8.95% |
| basi0g02.png |  |  | -0.00% |
| basi0g04.png |  |  | +55.39% |
| basi0g08.png |  |  | -1.18% |
| basi0g16.png |  |  | +1.79% |
| basi2c08.png |  |  | +2.11% |
| basi2c16.png |  |  | -0.03% |
| basi3p01.png |  |  | +1.69% |
| basi3p02.png |  |  | -0.71% |
| basi3p04.png |  |  | -0.57% |
| basi3p08.png |  |  | -1.61% |
| basi4a08.png |  |  | +1.51% |
| basi4a16.png |  |  | -5.46% |
| basi6a08.png |  |  | -3.54% |
| basi6a16.png |  |  | -9.80% |
| basn0g01.png |  |  | -0.17% |
| basn0g02.png |  |  | -0.17% |
| basn0g04.png |  |  | +2.22% |
| basn0g08.png |  |  | -4.85% |
| basn0g16.png |  |  | +3.18% |
| basn2c08.png |  |  | +23.96% |
| basn2c16.png |  |  | -6.88% |
| basn3p01.png |  |  | +3.52% |
| basn3p02.png |  |  | -1.81% |
| basn3p04.png |  |  | +1.56% |
| basn3p08.png |  |  | -5.33% |
| basn4a08.png |  |  | +0.17% |
| basn4a16.png |  |  | -0.45% |
| basn6a08.png |  |  | -2.33% |
| basn6a16.png |  |  | -5.91% |

To repeat, use the same dependencies and compiler for both versions.
Build the E3 and E4 png libraries with distinct crate metadata and their
corresponding fdeflate revisions. Compile benches/huffman.rs with rustc
--edition 2021 -O, both dependency search paths and --extern aliases
base and updated. Pass PNG paths as arguments. The synthetic input uses
the encoder settings and field generator in benches/idat.rs.

# Extreme 0.18.1E3

Windows release, alternating AB/BA. Each pair shares the compressed input.
Inflate-only tests use 16 pairs after two warmups. Full PNG uses 40 pairs
after four warmups. Compare fdeflate 0.3.7 against the vendored revision
and PNG E2 against E3. The last column is the median of pairwise changes,
not the change between the separate time medians. See [raw timings](inflate.csv).

| Input | Baseline ms | Updated ms | Paired time change |
|---|---:|---:|---:|
| Period 4 bytes | 0.6088 | 0.5004 | -17.72% |
| Period 16 bytes | 0.6004 | 0.4808 | -22.16% |
| Period 128 bytes | 0.5967 | 0.4633 | -21.76% |
| Period 8192 bytes | 0.6154 | 0.4913 | -20.56% |
| Mixed residuals | 5.6113 | 5.1880 | -5.58% |
| RGBA8 Up IDAT | 50.5669 | 52.9758 | -0.38% |
| RGBA8 Up frame | 43.1838 | 43.0896 | -0.05% |

The 4 MiB periodic and mixed streams use flate2 fast compression.
IDAT is the concatenated zlib stream from a synthetic 2048-square RGBA8
PNG. Full-frame timing is effectively unchanged. No application speedup
is inferred. Repeated bytes in real files may compress differently.

Build with the same release toolchain. Compile benches/inflate.rs and
benches/idat.rs with rustc --edition 2021 -C opt-level=3 and the release
dependency search path. Supply the crates.io fdeflate rlib as --extern stock,
the vendored rlib as --extern updated, and flate2 or png respectively.
For benches/paired_rgba.rs use the E2 png rlib as stock and E3 as png.

# Extreme 0.18.1E2

RGBA8 Up, 2048 x 2048, identical compressed stream and reused output.
Four warmup pairs, then 40 pairs alternating AB and BA within one process.
The first two pairs verify every pixel. The median paired time ratio was
0.9992 (E2 / original png 0.18.1). E2 won 20 of 40 pairs. Separate
medians were 85.04 and 84.51 ms respectively. This indicates parity,
not a demonstrated speedup. Earlier separate-process runs varied widely,
including a 163 ms E2 frame. See [all readings](filters.csv).

For Paeth with zero residuals, the median of four runs fell from 21.20 ms
in E to 2.37 ms in E2. Each run uses the median of seven batches after
warmup, each batch covering 2048 rows of 8192 bytes and including zeroing.
The kernel test excludes DEFLATE. The last CSV column is a byte sum for
kernels and compressed length for separate-process frame runs.

Run `cargo run --release --features benchmarks --example filters`
using the same example in both trees. For paired frames build the original
crate with default features and E2 with benchmarks enabled in the same
target directory, saving each libpng.rlib separately. Compile with
`rustc --edition 2021 -C opt-level=3 -L dependency=target/release/deps --extern stock=target/liboriginal.rlib --extern png=target/release/libpng.rlib benches/paired_rgba.rs`.

The decoder allows up to 32 KiB per inflate step instead of 8 KiB.
It can buffer more data ahead of a row, bounded by remaining frame bytes.

# Original Extreme 0.18.1E results

# Decoder timings

Windows release build, deterministic synthetic inputs, no file I/O.
Each result is the median of four process medians (AB, BA, AB, BA).
One warmup and nine timed iterations per process, three timed for 16K.
Includes decoder setup and finish. Encoding, output allocation and byte checks
are outside the timer. A negative time change is faster. Noise and input
structure matter, especially for compressed data. See [raw data](results.csv).

| Input | API | png 0.18.1 ms | Extreme ms | Time change |
|---|---|---:|---:|---:|
| Gray8-narrow | row | 3.323 | 2.890 | -13.0% |
| Gray8-narrow | frame | 3.068 | 3.031 | -1.2% |
| RGB8 | row | 34.422 | 30.600 | -11.1% |
| RGB8 | frame | 34.355 | 31.293 | -8.9% |
| RGBA8 | row | 88.139 | 82.088 | -6.9% |
| RGBA8 | frame | 80.024 | 85.773 | +7.2% |
| Gray16-strip | row | 13.819 | 14.443 | +4.5% |
| Gray16-strip | frame | 13.577 | 13.287 | -2.1% |
| RGBA8-paeth | row | 12.601 | 12.101 | -4.0% |
| RGBA8-paeth | frame | 13.076 | 12.621 | -3.5% |
| Gray8-16K | row | 89.709 | 90.094 | +0.4% |
| Gray8-16K | frame | 109.150 | 100.143 | -8.3% |

Run `cargo run --release --locked --example extreme` and repeat with
`-- --16k`. For the baseline use the same examples/extreme.rs with the
original png 0.18.1 crate and identical dependency versions. Gray8-16K
uses 16-pixel tiles and Up filtering. It is not representative of photos.
The row case consumes borrowed slices. The frame case fills a reusable buffer.
