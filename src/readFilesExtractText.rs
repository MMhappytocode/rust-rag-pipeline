use std::fs;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use pdf_extract::extract_text;
use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

pub fn read_directory(directory: &Path) -> io::Result<Vec<(String, String)>> {
    let mut documents = Vec::new();

    for entry in fs::read_dir(directory)? {
        let path = entry?.path();

        if path.is_dir() {
            documents.extend(read_directory(&path)?);
        } else if path.is_file() {
            match extract_document_text(&path) {
                Ok(Some(contents)) => {
                    documents.push((path.display().to_string(), contents));
                }
                Ok(None) => {}
                Err(error) => eprintln!("Could not read {}: {}", path.display(), error),
            }
        }
    }

    Ok(documents)
}

fn extract_document_text(path: &Path) -> io::Result<Option<String>> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase());

    match extension.as_deref() {
        Some("txt" | "md" | "rs" | "toml" | "json" | "yaml" | "yml" | "csv" | "html" | "xml" | "css" | "js" | "ts" | "rtf" | "log" | "ini" | "env") => {
            Ok(fs::read_to_string(path).ok())
        }
        Some("pdf") => extract_text(path)
            .map(Some)
            .map_err(|error| io::Error::other(error.to_string())),
        Some("docx" | "pptx" | "xlsx") => extract_office_text(path),
        _ => Ok(None),
    }
}

fn extract_office_text(path: &Path) -> io::Result<Option<String>> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let mut text = String::new();

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let name = entry
            .name()
            .ok()
            .map(|name| name.into_owned())
            .unwrap_or_default();

        let is_content_xml = name.starts_with("word/")
            && name.ends_with(".xml")
            || name.starts_with("ppt/slides/")
            && name.ends_with(".xml")
            || name.starts_with("xl/worksheets/")
            && name.ends_with(".xml")
            || name == "xl/sharedStrings.xml";

        if is_content_xml {
            let mut xml = String::new();
            entry.read_to_string(&mut xml)?;

            let mut reader = Reader::from_str(&xml);
            reader.config_mut().trim_text(true);
            let mut buffer = Vec::new();

            loop {
                match reader.read_event_into(&mut buffer) {
                    Ok(Event::Text(value)) => {
                        let decoded = value.xml10_content();
                        text.push_str(&decoded);
                        text.push(' ');
                    }
                    Ok(Event::Eof) => break,
                    Err(error) => {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, error));
                    }
                    _ => {}
                }
                buffer.clear();
            }

            text.push('\n');
        }
    }

    Ok((!text.trim().is_empty()).then_some(text))
}