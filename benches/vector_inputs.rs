use std::io::Write;
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    for (b, depth, color) in [
        (1, 8, 0),
        (2, 8, 4),
        (3, 8, 2),
        (4, 8, 6),
        (6, 16, 2),
        (8, 16, 6),
    ] {
        for filter in [1u8, 3, 4] {
            let mut data = Vec::from(*b"\x89PNG\r\n\x1a\n");
            let mut chunk = |kind: &[u8; 4], payload: &[u8]| {
                data.extend((payload.len() as u32).to_be_bytes());
                let offset = data.len();
                data.extend(kind);
                data.extend(payload);
                data.extend(crc32fast::hash(&data[offset..]).to_be_bytes());
            };
            chunk(b"IHDR", &[0, 0, 4, 0, 0, 0, 4, 0, depth, color, 0, 0, 0]);
            let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
            let mut row = vec![0; 1024 * b + 1];
            row[0] = filter;
            for y in 0..1024 {
                for (x, v) in row[1..].iter_mut().enumerate() {
                    *v = (((x / 11 + y * 3) ^ (x / 29 + y / 9)) % 13) as u8;
                }
                enc.write_all(&row).unwrap();
            }
            chunk(b"IDAT", &enc.finish().unwrap());
            chunk(b"IEND", &[]);
            std::fs::write(dir.join(format!("b{b}-f{filter}.png")), data).unwrap();
        }
    }
}
