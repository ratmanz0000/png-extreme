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
