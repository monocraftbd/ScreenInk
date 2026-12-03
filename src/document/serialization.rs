use super::{Document, DrawingObject};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

/// Saves the document's vector annotations to a JSON file.
pub fn save_document_to_file<P: AsRef<Path>>(doc: &Document, path: P) -> anyhow::Result<()> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, doc)?;
    Ok(())
}

/// Loads vector annotations from a JSON file, migrates legacy schemas, and recomputes smoothing.
pub fn load_document_from_file<P: AsRef<Path>>(path: P) -> anyhow::Result<Document> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut doc: Document = serde_json::from_reader(reader)?;
    doc.migrate_legacy();

    for obj in &mut doc.objects {
        if let DrawingObject::Stroke(ref mut stroke) = obj {
            stroke.compute_smoothing();
        }
    }
    Ok(doc)
}
