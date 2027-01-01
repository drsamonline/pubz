use crate::core::xhtml::{escape_xml, extract_title_or_fallback, html_to_xhtml};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

#[derive(Debug, Clone)]
pub struct ChapterInput {
    pub path: PathBuf,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct BookMeta {
    pub title: String,
    pub author: String,
    pub language: String,
    pub book_uuid: String,
}

const EINK_CSS: &str = "body{font-family:serif;line-height:1.55;margin:5%;color:#111;}\n\
h1,h2,h3{font-family:sans-serif;line-height:1.25;margin-top:1.4em;}\n\
p{margin:0.6em 0;text-align:justify;}\n\
pre,code{font-family:monospace;font-size:0.9em;}\n";

pub fn build_epub(
    meta: &BookMeta,
    chapters: &[ChapterInput],
    out_path: &Path,
) -> Result<u64, String> {
    if chapters.is_empty() {
        return Err("At least one HTML chapter is required".to_string());
    }

    let file = File::create(out_path)
        .map_err(|e| format!("Failed to create '{}': {e}", out_path.display()))?;
    let mut zip = ZipWriter::new(file);

    // 1. mimetype MUST be first and Stored (uncompressed)
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("mimetype", stored)
        .map_err(|e| format!("ZIP mimetype error: {e}"))?;
    zip.write_all(b"application/epub+zip")
        .map_err(|e| format!("ZIP write error: {e}"))?;

    let deflated = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9));

    // 2. META-INF/container.xml
    zip.start_file("META-INF/container.xml", deflated)
        .map_err(|e| format!("ZIP container error: {e}"))?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
          <container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n  \
            <rootfiles>\n    \
              <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n  \
            </rootfiles>\n\
          </container>\n",
    )
    .map_err(|e| format!("ZIP write error: {e}"))?;

    // 3. OEBPS/style.css
    zip.start_file("OEBPS/style.css", deflated)
        .map_err(|e| format!("ZIP style.css error: {e}"))?;
    zip.write_all(EINK_CSS.as_bytes())
        .map_err(|e| format!("ZIP write error: {e}"))?;

    // 4. Chapters
    let mut chap_records: Vec<(String, String)> = Vec::with_capacity(chapters.len());
    for (idx, ch) in chapters.iter().enumerate() {
        let raw = fs::read_to_string(&ch.path)
            .map_err(|e| format!("Failed to read '{}': {e}", ch.path.display()))?;
        let title = if ch.title.trim().is_empty() {
            extract_title_or_fallback(&raw, &format!("Chapter {}", idx + 1))
        } else {
            ch.title.clone()
        };
        let fname = format!("chap_{:03}.xhtml", idx + 1);
        let xhtml = html_to_xhtml(&raw, &title);
        zip.start_file(format!("OEBPS/{fname}"), deflated)
            .map_err(|e| format!("ZIP chapter error: {e}"))?;
        zip.write_all(xhtml.as_bytes())
            .map_err(|e| format!("ZIP write error: {e}"))?;
        chap_records.push((fname, title));
    }

    // 5. OEBPS/nav.xhtml
    zip.start_file("OEBPS/nav.xhtml", deflated)
        .map_err(|e| format!("ZIP nav error: {e}"))?;
    zip.write_all(render_nav(&meta.title, &chap_records).as_bytes())
        .map_err(|e| format!("ZIP write error: {e}"))?;

    // 6. OEBPS/toc.ncx
    zip.start_file("OEBPS/toc.ncx", deflated)
        .map_err(|e| format!("ZIP ncx error: {e}"))?;
    zip.write_all(render_ncx(meta, &chap_records).as_bytes())
        .map_err(|e| format!("ZIP write error: {e}"))?;

    // 7. OEBPS/content.opf
    zip.start_file("OEBPS/content.opf", deflated)
        .map_err(|e| format!("ZIP opf error: {e}"))?;
    zip.write_all(render_opf(meta, &chap_records).as_bytes())
        .map_err(|e| format!("ZIP write error: {e}"))?;

    zip.finish().map_err(|e| format!("ZIP finish error: {e}"))?;
    let size = fs::metadata(out_path).map(|m| m.len()).unwrap_or(0);
    Ok(size)
}

fn render_nav(book_title: &str, chapters: &[(String, String)]) -> String {
    let mut items = String::new();
    for (fname, title) in chapters {
        items.push_str(&format!(
            "      <li><a href=\"{fname}\">{}</a></li>\n",
            escape_xml(title)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n\
         <head><meta charset=\"UTF-8\"/><title>{}</title></head>\n\
         <body>\n  <nav epub:type=\"toc\" id=\"toc\">\n    <h1>Table of Contents</h1>\n    <ol>\n{items}    </ol>\n  </nav>\n</body>\n</html>\n",
        escape_xml(book_title)
    )
}

fn render_ncx(meta: &BookMeta, chapters: &[(String, String)]) -> String {
    let mut nav_points = String::new();
    for (idx, (fname, title)) in chapters.iter().enumerate() {
        let ord = idx + 1;
        nav_points.push_str(&format!(
            "    <navPoint id=\"navPoint-{ord}\" playOrder=\"{ord}\">\n      \
               <navLabel><text>{}</text></navLabel>\n      \
               <content src=\"{fname}\"/>\n    \
             </navPoint>\n",
            escape_xml(title)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\">\n  \
           <head><meta name=\"dtb:uid\" content=\"urn:uuid:{}\"/></head>\n  \
           <docTitle><text>{}</text></docTitle>\n  \
           <navMap>\n{nav_points}  </navMap>\n\
         </ncx>\n",
        escape_xml(&meta.book_uuid),
        escape_xml(&meta.title)
    )
}

fn render_opf(meta: &BookMeta, chapters: &[(String, String)]) -> String {
    let modified = current_utc_iso();
    let mut manifest = String::from(
        "    <item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>\n    \
         <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n    \
         <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\n",
    );
    let mut spine = String::new();
    for (idx, (fname, _)) in chapters.iter().enumerate() {
        let id = format!("ch{}", idx + 1);
        manifest.push_str(&format!(
            "    <item id=\"{id}\" href=\"{fname}\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine.push_str(&format!("    <itemref idref=\"{id}\"/>\n"));
    }

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <package xmlns=\"http://www.idpf.org/2007/opf\" unique-identifier=\"pub-id\" version=\"3.0\">\n  \
           <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n    \
             <dc:identifier id=\"pub-id\">urn:uuid:{}</dc:identifier>\n    \
             <dc:title>{}</dc:title>\n    \
             <dc:creator>{}</dc:creator>\n    \
             <dc:language>{}</dc:language>\n    \
             <meta property=\"dcterms:modified\">{modified}</meta>\n  \
           </metadata>\n  \
           <manifest>\n{manifest}  </manifest>\n  \
           <spine toc=\"ncx\">\n{spine}  </spine>\n\
         </package>\n",
        escape_xml(&meta.book_uuid),
        escape_xml(&meta.title),
        escape_xml(&meta.author),
        escape_xml(&meta.language)
    )
}

pub fn new_uuid() -> String {
    Uuid::new_v4().to_string()
}

fn current_utc_iso() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let sod = secs % 86_400;
    let (h, m, s) = (sod / 3600, (sod % 3600) / 60, sod % 60);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if mo <= 2 { 1 } else { 0 };
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::ZipArchive;

    #[test]
    fn epub_writes_mimetype_first_and_stored() {
        let dir = std::env::temp_dir().join(format!(
            "pubz_test_{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let ch1 = dir.join("ch1.html");
        fs::write(&ch1, "<h1>Intro</h1><p>Hello EPUB3</p>").unwrap();
        let out = dir.join("book.epub");

        let meta = BookMeta {
            title: "Test Book".to_string(),
            author: "Dr. Sohil Momin".to_string(),
            language: "en".to_string(),
            book_uuid: new_uuid(),
        };
        build_epub(&meta, &[ChapterInput { path: ch1, title: "Intro".to_string() }], &out).unwrap();

        let f = File::open(&out).unwrap();
        let mut z = ZipArchive::new(f).unwrap();
        let first = z.by_index(0).unwrap();
        assert_eq!(first.name(), "mimetype");
        assert_eq!(first.compression(), CompressionMethod::Stored);

        let _ = fs::remove_dir_all(&dir);
    }
}
