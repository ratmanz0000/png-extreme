use std::{hint::black_box, time::Instant};
fn main() {
    println!("filter,bpp,round,e5_us,e6_us");
    for bpp in [1u8, 2, 3, 4, 6, 8] {
        let size = bpp as usize * 2048;
        let prev: Vec<u8> = (0..size)
            .map(|i| ((i * 31 + i / 9) ^ (i / 17)) as u8)
            .collect();
        let raw: Vec<u8> = (0..size)
            .map(|i| ((i * 53 + i / 13) ^ (i / 47)) as u8)
            .collect();
        macro_rules! bench {
            ($filter:ident) => {{
                for i in 0..14 {
                    let mut a = raw.clone();
                    let mut b = raw.clone();
                    let mut times = [0.; 2];
                    for j in 0..2 {
                        let k = (i + j) % 2;
                        let now = Instant::now();
                        if k == 0 {
                            for _ in 0..256 {
                                e5::benchable_apis::unfilter(
                                    black_box(e5::Filter::$filter),
                                    bpp,
                                    black_box(&prev),
                                    black_box(&mut a),
                                );
                            }
                        } else {
                            for _ in 0..256 {
                                e6::benchable_apis::unfilter(
                                    black_box(e6::Filter::$filter),
                                    bpp,
                                    black_box(&prev),
                                    black_box(&mut b),
                                );
                            }
                        }
                        times[k] = now.elapsed().as_secs_f64() * 1e6;
                    }
                    assert_eq!(a, b);
                    if i >= 2 {
                        println!(
                            "{},{},{},{:.3},{:.3}",
                            stringify!($filter),
                            bpp,
                            i - 2,
                            times[0],
                            times[1]
                        );
                    }
                }
            }};
        }
        bench!(Sub);
        bench!(Avg);
        bench!(Paeth);
    }
}
