use std::{io::Cursor, time::Instant};
fn main() {
    eprintln!("available {:?}", std::thread::available_parallelism());
    let inputs: Vec<_> = std::env::args()
        .skip(1)
        .map(|p| std::fs::read(p).unwrap())
        .collect();
    let mut outputs: Vec<_> = inputs
        .iter()
        .map(|data| {
            vec![
                0u8;
                png::Decoder::new(Cursor::new(data))
                    .read_info()
                    .unwrap()
                    .output_buffer_size()
                    .unwrap()
            ]
        })
        .collect();
    let mut hashes = vec![];
    println!("round,threads,ms");
    for i in 0..12 {
        for j in 0..3 {
            let threads = [1, 2, 4][(i / 2 + if i % 2 == 0 { j } else { 2 - j }) % 3];
            let mut jobs: Vec<_> = inputs
                .iter()
                .zip(&mut outputs)
                .map(|(input, output)| png::DecodeJob::new(input, output))
                .collect();
            let now = Instant::now();
            let results = png::decode_batch(&mut jobs, threads);
            let time = now.elapsed().as_secs_f64() * 1000.;
            assert_eq!(results.len(), inputs.len());
            assert!(results.iter().all(Result::is_ok));
            let sums: Vec<_> = outputs.iter().map(|o| crc32fast::hash(o)).collect();
            if hashes.is_empty() {
                hashes = sums.clone();
            }
            assert_eq!(hashes, sums);
            if i >= 3 {
                println!("{},{},{:.3}", i - 3, threads, time);
            }
        }
    }
}
