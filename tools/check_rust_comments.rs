use std::{env, fs, path::{Path, PathBuf}, process};

fn next_char(bytes: &[u8], index: usize) -> usize {
    if index >= bytes.len() {
        return index;
    }
    let width = match bytes[index] {
        0x00..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 1,
    };
    (index + width).min(bytes.len())
}

fn skip_quoted(bytes: &[u8], mut index: usize, quote: u8) -> usize {
    index += 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index = (index + 2).min(bytes.len()),
            current if current == quote => return index + 1,
            _ => index = next_char(bytes, index),
        }
    }
    bytes.len()
}

fn skip_char(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 1;
    if index >= bytes.len() {
        return None;
    }
    if bytes[index] == b'\\' {
        index += 1;
        if index >= bytes.len() {
            return None;
        }
        if bytes[index] == b'u' && bytes.get(index + 1) == Some(&b'{') {
            index += 2;
            while index < bytes.len() && bytes[index] != b'}' {
                index += 1;
            }
            if index >= bytes.len() {
                return None;
            }
            index += 1;
        } else {
            index = next_char(bytes, index);
        }
    } else {
        index = next_char(bytes, index);
    }
    (bytes.get(index) == Some(&b'\'')).then_some(index + 1)
}

fn raw_string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start;
    if bytes.get(index..index + 2) == Some(b"br")
        || bytes.get(index..index + 2) == Some(b"cr")
    {
        index += 1;
    }
    if bytes.get(index) != Some(&b'r') {
        return None;
    }
    index += 1;
    let hashes_start = index;
    while bytes.get(index) == Some(&b'#') {
        index += 1;
    }
    let hashes = index - hashes_start;
    if bytes.get(index) != Some(&b'"') {
        return None;
    }
    index += 1;
    while index < bytes.len() {
        if bytes[index] == b'"'
            && bytes.get(index + 1..index + 1 + hashes)
                == Some(&bytes[hashes_start..hashes_start + hashes])
        {
            return Some(index + 1 + hashes);
        }
        index = next_char(bytes, index);
    }
    Some(bytes.len())
}

fn first_comment(source: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut index = 0;
    if bytes.starts_with(b"#!") && !bytes.starts_with(b"#![") {
        while index < bytes.len() && bytes[index] != b'\n' {
            index += 1;
        }
    }
    while index < bytes.len() {
        if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'/') {
            return Some(index);
        }
        if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'*') {
            return Some(index);
        }
        if let Some(end) = raw_string_end(bytes, index) {
            index = end;
            continue;
        }
        if bytes[index] == b'"' {
            index = skip_quoted(bytes, index, b'"');
            continue;
        }
        if bytes[index] == b'\'' {
            if let Some(end) = skip_char(bytes, index) {
                index = end;
                continue;
            }
        }
        index = next_char(bytes, index);
    }
    None
}

fn visit(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            visit(&entry?.path(), files)?;
        }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
        files.push(path.to_owned());
    }
    Ok(())
}

fn check_path(path: &Path) -> std::io::Result<bool> {
    let mut files = Vec::new();
    visit(path, &mut files)?;
    let mut clean = true;
    for file in files {
        let source = fs::read_to_string(&file)?;
        if let Some(offset) = first_comment(&source) {
            let prefix = &source[..offset];
            let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
            let column = prefix
                .rsplit_once('\n')
                .map_or(prefix.len() + 1, |(_, tail)| tail.len() + 1);
            println!("{}:{line}:{column}: Rust comment found", file.display());
            clean = false;
        }
    }
    Ok(clean)
}

fn main() {
    let paths: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        eprintln!("Provide one or more source paths.");
        process::exit(2);
    }
    let mut clean = true;
    for path in paths {
        match check_path(&path) {
            Ok(path_clean) => clean &= path_clean,
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                clean = false;
            }
        }
    }
    if !clean {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::first_comment;

    #[test]
    fn ignores_comment_markers_in_literals_and_attributes() {
        let source = r####"#![allow(dead_code)]
let url = "https://example.org/a//b";
let raw = r###"/* literal */ // literal"###;
let lifetime: &str = "value";
let character = '\'';
"####;
        assert_eq!(first_comment(source), None);
    }

    #[test]
    fn finds_line_and_block_comments_after_literals() {
        let marker = "/";
        let line = format!("let url = {:?}; {marker}{marker} hidden", "https://example.org");
        assert!(first_comment(&line).is_some());
        let block = format!("let value = {:?}; {marker}* hidden *{marker}", "/* literal */");
        assert!(first_comment(&block).is_some());
    }

    #[test]
    fn distinguishes_lifetimes_and_skips_shebangs() {
        let source = "#!/usr/bin/env rustx\nfn borrow<'a>(value: &'a str) -> &'a str { value }";
        assert_eq!(first_comment(source), None);
    }
}
