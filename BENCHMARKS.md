# Extreme 0.18.1E7

Windows x86-64, four available logical processors. Measurements include
worker startup and shutdown. Disk reads and output allocation are excluded.

## Independent images

[Raw batch times](batch.csv). Eight inputs comprise the four kodim files,
Fantasy Digital Painting and the three four-byte-per-pixel inputs from
benches/vector_inputs.rs. Run benches/batch.rs with the matching paths.
The benchmark alternates the order of concurrency settings, warms up for
three rounds, then verifies decoded CRCs after each of nine measured rounds.
The baseline is E7 serial batch mode. Timings do not measure an application.

| Total threads | Median ms | Speedup |
|---|---:|---:|
| 1 | 81.318 | 1.00x |
| 2 | 48.002 | 1.69x |
| 4 | 41.758 | 1.95x |

The caller also works. A shared permit budget caps extra threads at the
available parallelism minus one, up to seven, across simultaneous calls.
No nested pipelines run in batches. Auto mode serializes batches under
64 KiB of compressed input. Caller-owned output and per-job limits still
need a total memory budget appropriate to the workload.

## One image

A native worker reconstructs stripes in the caller's existing output buffer
while the calling thread inflates the next rows. The queue holds at most two
stripe descriptors. Stripes hold up to 64 lines targeting 128 KiB each.
Only fresh, non-interlaced static frames without conversion, at least 2 MiB,
64 rows and 512 bytes per row are eligible. Three or more Average or Paeth
rows among the first eight qualify. Otherwise decoding continues serially.

[16K times](pipeline16k.csv) compare E7 serial and automatic next_frame
on the same 16384-square Gray8 Paeth stream. Run benches/pipeline16k.rs.
One warmup pair and four alternating pairs with every pixel checked after
timing. Both modes reuse one 256 MiB output buffer.

Serial median 993.95 ms.

Automatic median 788.93 ms.

[Frame comparisons](pipeline.csv) use benches/huffman.rs with base E6
and updated E7. Two warmup pairs then 20 alternating pairs per file. The
last output in each batch is compared byte for byte. File names bN-fM
refer to bytes per pixel and filter numbers 1 (Sub), 3 (Average), 4 (Paeth)
from benches/vector_inputs.rs. Negative time changes are faster. Small
changes may be measurement noise. The first-row heuristic can miss a later
change of filters. Results on other CPUs and workloads may differ.

| Set or file | Median paired change |
|---|---:|
| **18 synthetic** | **-1.58%** |
| b1-f1.png | -0.36% |
| b1-f3.png | -1.47% |
| b1-f4.png | +0.87% |
| b2-f1.png | +1.15% |
| b2-f3.png | -6.07% |
| b2-f4.png | -29.47% |
| b3-f1.png | -0.41% |
| b3-f3.png | -1.69% |
| b3-f4.png | -20.69% |
| b4-f1.png | -0.29% |
| b4-f3.png | +1.80% |
| b4-f4.png | -15.34% |
| b6-f1.png | -5.54% |
| b6-f3.png | -4.21% |
| b6-f4.png | -19.28% |
| b8-f1.png | +0.66% |
| b8-f3.png | -0.13% |
| b8-f4.png | -5.34% |
| **15 benchmark** | **-0.38%** |
| Exoplanet_Phase_Curve_(Diagram)_indexed_gimp.png | -3.84% |
| Exoplanet_Phase_Curve_(Diagram).png | -6.49% |
| Fantasy_Digital_Painting.png | -29.85% |
| kodim02.png | -0.38% |
| kodim07.png | +1.03% |
| kodim17.png | +0.03% |
| kodim23.png | -2.40% |
| Lohengrin_-_Illustrated_Sporting_and_Dramatic_News.png | +5.98% |
| lorem_ipsum_oxipng.png | -3.54% |
| lorem_ipsum_screenshot.png | +0.15% |
| paletted-zune.png | -2.54% |
| tango-icon-address-book-new-128-rsvg-convert.png | -3.35% |
| tango-icon-address-book-new-16.png | +0.88% |
| tango-icon-address-book-new-32.png | +7.05% |
| Transparency.png | +4.58% |
| **30 PngSuite** | **+0.33%** |
| basi0g01.png | -0.23% |
| basi0g02.png | +0.31% |
| basi0g04.png | -1.32% |
| basi0g08.png | -0.06% |
| basi0g16.png | -1.13% |
| basi2c08.png | +1.12% |
| basi2c16.png | +1.67% |
| basi3p01.png | -0.20% |
| basi3p02.png | -0.06% |
| basi3p04.png | -1.36% |
| basi3p08.png | +3.20% |
| basi4a08.png | -1.33% |
| basi4a16.png | +3.05% |
| basi6a08.png | +1.07% |
| basi6a16.png | +0.69% |
| basn0g01.png | +0.15% |
| basn0g02.png | +0.25% |
| basn0g04.png | +0.65% |
| basn0g08.png | +1.00% |
| basn0g16.png | +0.52% |
| basn2c08.png | +1.68% |
| basn2c16.png | +0.58% |
| basn3p01.png | +0.09% |
| basn3p02.png | -0.07% |
| basn3p04.png | +0.35% |
| basn3p08.png | +0.83% |
| basn4a08.png | +0.82% |
| basn4a16.png | +0.18% |
| basn6a08.png | +0.19% |
| basn6a16.png | +1.08% |

# Extreme 0.18.1E6

SSE2 is a baseline feature on x86-64. The stable build selects it at compile
time, then dispatches by filter, bytes per pixel and row length. No AVX2 or
runtime CPU probing is needed. Other architectures and the nightly unstable
feature keep the existing paths. Rows shorter than 128 bytes keep their prior implementation.
A first Paeth row maps to Sub. Zero residual Paeth rows retain the copy shortcut.
Average on the first row uses the existing implementation.

[Filter timings](vector.csv) use 2048 pixels per row, 256 consecutive
reconstructions per batch, two warmups and 12 alternating measured pairs.
Each batch checks byte equality. A separate unit test checks the scalar PNG
formulas including unaligned row starts, guard bytes and short final blocks.

| Filter | Bytes per pixel | New SSE2 path | Median time change |
|---|---:|---|---:|
| Sub | 1 | yes | -69.9% |
| Avg | 1 | no | +11.7% |
| Paeth | 1 | no | +2.4% |
| Sub | 2 | yes | -64.3% |
| Avg | 2 | no | +2.1% |
| Paeth | 2 | no | +0.6% |
| Sub | 3 | yes | -22.0% |
| Avg | 3 | no | -0.5% |
| Paeth | 3 | no | -1.9% |
| Sub | 4 | yes | -21.9% |
| Avg | 4 | yes | -24.3% |
| Paeth | 4 | yes | -12.9% |
| Sub | 6 | no | -0.1% |
| Avg | 6 | yes | -17.9% |
| Paeth | 6 | no | +2.0% |
| Sub | 8 | no | +2.0% |
| Avg | 8 | yes | -19.4% |
| Paeth | 8 | yes | -19.7% |

[Full frame timings](vector-frames.csv) include header parsing, inflation,
unfiltering, next_frame and finish. Same optimized rustc build options and
same fdeflate rlib for E5 (base) and E6 (updated). Two warmups followed by
20 alternating pairs per input. Time excludes I/O and output allocation.
These are Windows results on one machine. Small differences can be noisy.
Negative is faster. Filter gains do not transfer directly to overall time.

Use rustc --edition 2021 -O with the benchmarks feature enabled in both PNG
libraries. Compile benches/vector.rs with --extern aliases e5 and e6. Build
benches/vector_inputs.rs with flate2 and crc32fast, then pass a new directory
to generate the synthetic PNGs. The names give bytes per pixel and filter
numbers 1 (Sub), 3 (Average), 4 (Paeth). Compile benches/huffman.rs with
aliases base and updated and pass these files, tests/benches/*.png and
tests/pngsuite/bas*.png. Link all builds with the same dependency search paths.

| Image set or file | Median time change |
|---|---:|
| **18 synthetic frames** | **-1.13%** |
| b1-f1.png | -7.32% |
| b1-f3.png | -5.30% |
| b1-f4.png | +2.33% |
| b2-f1.png | -1.15% |
| b2-f3.png | +2.46% |
| b2-f4.png | +1.49% |
| b3-f1.png | +1.79% |
| b3-f3.png | +4.41% |
| b3-f4.png | -1.11% |
| b4-f1.png | +3.67% |
| b4-f3.png | +4.41% |
| b4-f4.png | -3.49% |
| b6-f1.png | -1.97% |
| b6-f3.png | -1.39% |
| b6-f4.png | -4.65% |
| b8-f1.png | -1.27% |
| b8-f3.png | -1.57% |
| b8-f4.png | -0.72% |
| **15 benchmark files** | **-0.94%** |
| Exoplanet_Phase_Curve_(Diagram)_indexed_gimp.png | +3.66% |
| Exoplanet_Phase_Curve_(Diagram).png | -1.56% |
| Fantasy_Digital_Painting.png | -0.94% |
| kodim02.png | -0.69% |
| kodim07.png | -1.34% |
| kodim17.png | -0.94% |
| kodim23.png | +0.28% |
| Lohengrin_-_Illustrated_Sporting_and_Dramatic_News.png | +3.20% |
| lorem_ipsum_oxipng.png | +3.28% |
| lorem_ipsum_screenshot.png | +5.75% |
| paletted-zune.png | +4.71% |
| tango-icon-address-book-new-128-rsvg-convert.png | -7.85% |
| tango-icon-address-book-new-16.png | -2.50% |
| tango-icon-address-book-new-32.png | -1.89% |
| Transparency.png | -2.10% |
| **30 PngSuite files** | **+0.21%** |
| basi0g01.png | +0.17% |
| basi0g02.png | -0.47% |
| basi0g04.png | -0.19% |
| basi0g08.png | -0.30% |
| basi0g16.png | +0.47% |
| basi2c08.png | +2.72% |
| basi2c16.png | +0.79% |
| basi3p01.png | +1.12% |
| basi3p02.png | +0.80% |
| basi3p04.png | -0.26% |
| basi3p08.png | +0.02% |
| basi4a08.png | +0.95% |
| basi4a16.png | +0.66% |
| basi6a08.png | +1.98% |
| basi6a16.png | -0.02% |
| basn0g01.png | +0.23% |
| basn0g02.png | +0.17% |
| basn0g04.png | -0.31% |
| basn0g08.png | +0.32% |
| basn0g16.png | -0.96% |
| basn2c08.png | +0.17% |
| basn2c16.png | +1.29% |
| basn3p01.png | +0.30% |
| basn3p02.png | +0.38% |
| basn3p04.png | +0.45% |
| basn3p08.png | +0.44% |
| basn4a08.png | +0.20% |
| basn4a16.png | -0.56% |
| basn6a08.png | -5.53% |
| basn6a16.png | -2.94% |

# Extreme 0.18.1E5

E5 probes 111 primary table entries with stride 37. At least 40 sampled
eight-bit literal entries enable a speculative read at bit 16.
Fixed blocks also enable it. The result is used only when the first two
literal entries actually consume 16 bits. No additional threads are started.
The stable x86-64 RGB Paeth path samples 32 adjacent pairs in the preceding
row for widths of at least 256 pixels. At least 26 identical pairs enable
a shortcut that checks equality again for each pixel. The check returns
early if fewer than two of the first eight pairs match, since even 24 more
matches could not reach 26.

[Two speculative reads](lanes-experiment.csv) were also measured, at
bits 16 and 24. That variant cost 0.9% at the median of 16 paired file
comparisons with E4. The [experimental diff](benches/second-lookahead.diff)
is for testing only. This run used 23 of 64 samples at stride 65 and predates the early exit
in the RGB sampler. Apply the zero-context diff with git apply --unidiff-zero
to test the experimental Huffman lookups with the release checksum path.
The default decoder retains only the verified bit-16 read. This is
single-threaded. Both designs leave all stream positions and checksums
dependent on the actual symbol boundaries.

[Full timings](lanes.csv) cover next_frame, reader setup and finish in memory.
Build E3, E4 and E5 as separate rlibs with the corresponding fdeflate versions
using rustc --edition 2021 -O and the same dependencies. Compile benches/lanes.rs
with --extern aliases e3, e4 and e5. Pass the synthetic file generated using
benches/idat.rs, tests/benches/*.png and tests/pngsuite/bas*.png as arguments.
The benchmark rotates all six orders for 24 timed rounds after two warmups,
with 1 to 40 decodes per batch. The last output in each batch is compared
byte for byte with E3. Entries below are median per-round changes in elapsed
time, negative is faster. These are descriptive results on one Windows machine.
The first 16 inputs informed tuning. The 30 PngSuite inputs are additional
checks. Minor changes may reflect noise. No application timing is implied.

| File | E4 vs E3 | E5 vs E3 | E5 vs E4 |
|---|---:|---:|---:|
| synthetic.png | -9.89% | -8.89% | +1.07% |
| Exoplanet_Phase_Curve_(Diagram)_indexed_gimp.png | -1.31% | +0.44% | -0.01% |
| Exoplanet_Phase_Curve_(Diagram).png | -0.88% | -23.80% | -23.27% |
| Fantasy_Digital_Painting.png | -4.35% | +0.46% | +1.26% |
| kodim02.png | -4.61% | -6.65% | -1.78% |
| kodim07.png | -0.71% | +1.41% | +2.48% |
| kodim17.png | +0.97% | -0.78% | +0.70% |
| kodim23.png | -4.39% | -1.29% | +0.69% |
| Lohengrin_-_Illustrated_Sporting_and_Dramatic_News.png | -6.82% | -6.22% | +1.66% |
| lorem_ipsum_oxipng.png | -1.09% | +1.89% | +1.79% |
| lorem_ipsum_screenshot.png | -2.42% | -2.42% | +1.67% |
| paletted-zune.png | -0.71% | -4.35% | -4.50% |
| tango-icon-address-book-new-128-rsvg-convert.png | -2.52% | -2.20% | +0.57% |
| tango-icon-address-book-new-16.png | -1.09% | -1.87% | -0.40% |
| tango-icon-address-book-new-32.png | -1.30% | -1.73% | -0.45% |
| Transparency.png | -0.30% | +0.54% | -3.81% |
| basi0g01.png | +1.28% | +1.91% | +1.00% |
| basi0g02.png | +0.25% | -0.38% | -0.98% |
| basi0g04.png | -0.02% | +0.44% | +0.53% |
| basi0g08.png | +1.88% | +0.18% | -2.81% |
| basi0g16.png | -0.31% | +0.78% | +1.77% |
| basi2c08.png | +2.04% | +0.23% | -1.75% |
| basi2c16.png | +1.66% | +0.72% | -0.85% |
| basi3p01.png | -0.48% | +0.02% | +0.88% |
| basi3p02.png | +0.45% | -0.51% | -0.85% |
| basi3p04.png | -0.10% | +0.57% | +0.01% |
| basi3p08.png | -0.75% | -0.15% | -0.32% |
| basi4a08.png | -0.78% | +0.07% | +1.03% |
| basi4a16.png | -1.65% | -3.37% | -0.73% |
| basi6a08.png | +1.02% | +1.09% | -0.19% |
| basi6a16.png | -3.92% | -3.23% | -0.40% |
| basn0g01.png | +0.93% | +1.99% | +0.63% |
| basn0g02.png | +2.79% | +0.64% | -3.34% |
| basn0g04.png | +0.30% | -2.95% | -3.65% |
| basn0g08.png | +0.70% | +0.19% | -0.79% |
| basn0g16.png | +0.97% | +1.15% | +0.26% |
| basn2c08.png | +0.42% | +1.58% | +0.99% |
| basn2c16.png | +0.21% | +0.82% | +0.56% |
| basn3p01.png | +1.09% | -0.15% | +0.92% |
| basn3p02.png | -2.92% | -4.70% | -1.71% |
| basn3p04.png | -1.10% | +2.52% | +0.41% |
| basn3p08.png | -2.42% | -1.68% | +0.67% |
| basn4a08.png | +0.57% | -0.88% | -1.33% |
| basn4a16.png | -1.61% | -1.60% | +0.52% |
| basn6a08.png | +0.68% | +1.04% | +0.45% |
| basn6a16.png | -3.12% | -3.87% | -0.04% |
| Median, first 16 | -1.30% | -1.80% | +0.63% |
| Median, PngSuite | +0.27% | +0.19% | -0.02% |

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
