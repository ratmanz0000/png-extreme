use png::{benchable_apis::unfilter, Filter};
use std::{hint::black_box, time::Instant};
fn main() {
    let above: Vec<u8> = (0..8192).map(|i| (i * 73 + i / 251) as u8).collect();
    for (filter, repeated) in [
        (Filter::Up, false),
        (Filter::Sub, false),
        (Filter::Avg, false),
        (Filter::Paeth, false),
        (Filter::Paeth, true),
    ] {
        let mut row = above.clone();
        let mut times = Vec::new();
        for i in 0..8 {
            let start = Instant::now();
            for _ in 0..2048 {
                if repeated {
                    black_box(&mut row).fill(0);
                }
                unfilter(black_box(filter), 4, black_box(&above), black_box(&mut row));
            }
            if i > 0 {
                times.push(start.elapsed().as_secs_f64() * 1000.);
            }
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{filter:?} {repeated} {:.4} {}",
            times[3],
            row.iter().map(|&v| u64::from(v)).sum::<u64>()
        );
    }
}
