use std::{hint::black_box, io::Cursor, time::Instant};
fn main() {
    println!("file,round,codec,us");
    for arg in std::env::args().skip(1) {
        let bytes = std::fs::read(&arg).unwrap();
        let mut expected = Vec::new();
        let mut out = vec![
            0;
            base::Decoder::new(Cursor::new(&bytes))
                .read_info()
                .unwrap()
                .output_buffer_size()
                .unwrap()
        ];
        let n = (1000000 / bytes.len()).clamp(1, 40);
        macro_rules! run {
            ($lib:ident,$i:expr) => {{
                out.fill(71);
                let t = Instant::now();
                for _ in 0..n {
                    let mut reader = $lib::Decoder::new(Cursor::new(black_box(&bytes)))
                        .read_info()
                        .unwrap();
                    reader.next_frame(black_box(&mut out)).unwrap();
                    reader.finish().unwrap();
                }
                let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
                if expected.is_empty() {
                    expected = out.clone();
                }
                assert_eq!(out, expected);
                if $i >= 2 {
                    println!(
                        "{},{},{},{:.3}",
                        std::path::Path::new(&arg)
                            .file_name()
                            .unwrap()
                            .to_string_lossy(),
                        $i - 2,
                        stringify!($lib),
                        us
                    );
                }
            }};
        }
        for i in 0..22 {
            for j in 0..2 {
                if (j + i) % 2 == 0 {
                    run!(base, i)
                } else {
                    run!(updated, i)
                }
            }
        }
    }
}
