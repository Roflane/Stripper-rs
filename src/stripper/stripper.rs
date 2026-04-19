use std::{fs};
use std::path::Path;

#[macro_export]
macro_rules! str_u16 {
    ($expr:expr) => {
        $expr.encode_utf16().collect()
    };
}


pub fn process_file<T: PartialEq + Copy>(
    file_buffer: &mut [T],
    target: &[T],
    replacement: &[T],
) -> u64 {
    let mut replacements = 0;
    let mut i = 0;

    while i + target.len() <= file_buffer.len() {
        if &file_buffer[i..i + target.len()] == target {
            file_buffer[i..i + target.len()].copy_from_slice(replacement);
            i += target.len();
            replacements += 1;
        } else {
            i += 1;
        }
    }

    replacements
}

pub fn strip_u8(filename: &str, new_filename: &str, patterns: &[Vec<u8>]) -> u64 {
    let mut count: u64 = 0;

    if !Path::new(filename).exists() {
        eprintln!("File not found: {}", filename);
        return count;
    }

    let mut file_bytes = match fs::read(filename) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Failed to read file '{}': {}", filename, e);
            return count;
        }
    };

    for pattern in patterns {
        let replacement = vec![0x20; pattern.len()];
        let replaced = process_file(&mut file_bytes, pattern, &replacement);
        count += replaced;

        if replaced > 0 {
            println!("Replaced {:?} → {} times", String::from_utf8_lossy(&pattern), replaced);
        }
    }

    if let Err(e) = fs::write(new_filename, &file_bytes) {
        eprintln!("Failed to write file: {}", e);
    }

    count
}
pub fn strip_u16(filename: &str, new_filename: &str, patterns: &[Vec<u16>]) -> u64 {
    let mut count: u64 = 0;

    if !Path::new(filename).exists() {
        eprintln!("File not found: {}", filename);
        return count;
    }

    let file_bytes = match fs::read(filename) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Failed to read file '{}': {}", filename, e);
            return count;
        }
    };

    let mut utf16_buf: Vec<u16> = file_bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();


    for pattern in patterns {
        let replacement = vec![0x0020; pattern.len()];
        count = process_file(&mut utf16_buf, pattern, &replacement);

        if count > 0 {
            println!("Replaced {:?} → {} times", String::from_utf16(&pattern), count);
        }
    }

    let out_bytes: Vec<u8> = utf16_buf
        .iter()
        .flat_map(|&w| w.to_le_bytes())
        .collect();

    if let Err(e) = fs::write(new_filename, out_bytes) {
        eprintln!("Failed to write file: {}", e);
    }
    count
}


