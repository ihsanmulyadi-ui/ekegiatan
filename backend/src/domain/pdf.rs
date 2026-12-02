//! Pembuatan PDF di dalam proses memakai Typst sebagai pustaka (tanpa Chromium / proses luar).
//! Data masuk sebagai berkas virtual `data.json` dan hanya dibaca sebagai DATA oleh templat,
//! sehingga isi dari pengguna tidak pernah dievaluasi sebagai markup.

use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

const TEMPLAT: &str = include_str!("../../templat/dokumen.typ");
const LOGO: &[u8] = include_bytes!("../../templat/logo-fk-unisba.png");

static PUSTAKA: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

struct Fon {
    buku: LazyHash<FontBook>,
    fon: Vec<Font>,
}

fn fon() -> &'static Fon {
    static FON: OnceLock<Fon> = OnceLock::new();
    FON.get_or_init(|| {
        let fon: Vec<Font> = typst_assets::fonts()
            .flat_map(|data| Font::iter(Bytes::new(data)))
            .collect();
        Fon {
            buku: LazyHash::new(FontBook::from_fonts(&fon)),
            fon,
        }
    })
}

fn id_berkas(jalur: &str) -> Result<FileId, String> {
    let vp = VirtualPath::new(jalur).map_err(|e| format!("{e:?}"))?;
    Ok(FileId::new(RootedPath::new(VirtualRoot::Project, vp)))
}

struct Dunia {
    utama: Source,
    berkas: HashMap<FileId, Bytes>,
    hari_ini: chrono::NaiveDate,
}

impl World for Dunia {
    fn library(&self) -> &LazyHash<Library> {
        &PUSTAKA
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &fon().buku
    }
    fn main(&self) -> FileId {
        self.utama.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.utama.id() {
            Ok(self.utama.clone())
        } else {
            Err(FileError::NotSource)
        }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.utama.id() {
            return Ok(Bytes::from_string(self.utama.text().to_string()));
        }
        self.berkas.get(&id).cloned().ok_or(FileError::AccessDenied)
    }
    fn font(&self, index: usize) -> Option<Font> {
        fon().fon.get(index).cloned()
    }
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        use chrono::Datelike;
        Datetime::from_ymd(
            self.hari_ini.year(),
            u8::try_from(self.hari_ini.month()).ok()?,
            u8::try_from(self.hari_ini.day()).ok()?,
        )
    }
}

/// Render PDF dari data JSON. Dijalankan di thread pemblokir oleh pemanggil.
pub fn render(data: &serde_json::Value, hari_ini: chrono::NaiveDate) -> Result<Vec<u8>, String> {
    let id_utama = id_berkas("/dokumen.typ")?;
    let utama = Source::new(id_utama, TEMPLAT.to_string());
    let json = serde_json::to_vec(data).map_err(|e| e.to_string())?;
    let mut berkas = HashMap::new();
    berkas.insert(id_berkas("/data.json")?, Bytes::new(json));
    berkas.insert(id_berkas("/logo.png")?, Bytes::new(LOGO));
    let dunia = Dunia {
        utama,
        berkas,
        hari_ini,
    };
    let dok: typst_layout::PagedDocument = typst::compile(&dunia).output.map_err(|galat| {
        galat
            .iter()
            .map(|d| d.message.to_string())
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    typst_pdf::pdf(&dok, &typst_pdf::PdfOptions::default()).map_err(|galat| {
        galat
            .iter()
            .map(|d| d.message.to_string())
            .collect::<Vec<_>>()
            .join("; ")
    })
}
