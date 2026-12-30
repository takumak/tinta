//! Which installed font draws a character.

use std::sync::{Arc, LazyLock};

use resvg::usvg::{self, fontdb};
use usvg::{Font, FontData, FontFamily, FontKey};

/// The installed fonts, read when an SVG first has text and kept after.
struct Installed {
    db: fontdb::Database,
    ids: Vec<fontdb::ID>,
}

static INSTALLED: LazyLock<Installed> = LazyLock::new(|| {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let ids = db.faces().map(|face| face.id).collect();
    Installed { db, ids }
});

impl Installed {
    fn key(&self, id: fontdb::ID) -> Option<FontKey> {
        self.ids.iter().position(|other| *other == id).map(|i| FontKey(i as u64))
    }

    fn id(&self, key: FontKey) -> Option<fontdb::ID> {
        self.ids.get(usize::try_from(key.0).ok()?).copied()
    }

    fn query(&self, families: &[fontdb::Family], font: &Font) -> Option<fontdb::ID> {
        self.db.query(&fontdb::Query {
            families,
            weight: fontdb::Weight(font.weight()),
            stretch: font.stretch().into(),
            style: font.style().into(),
        })
    }

    fn draws(&self, id: fontdb::ID, c: char) -> bool {
        self.db
            .with_face_data(id, |data, index| {
                let font = skrifa::FontRef::from_index(data, index).ok()?;
                skrifa::charmap::Charmap::new(&font).map(c)
            })
            .flatten()
            .is_some()
    }
}

const JAPANESE: &[&str] = &["Yu Gothic", "Meiryo", "MS Gothic"];
const SIMPLIFIED: &[&str] = &["Microsoft YaHei", "SimSun"];
const TRADITIONAL: &[&str] = &["Microsoft JhengHei", "MingLiU"];
const KOREAN: &[&str] = &["Malgun Gothic"];
const OTHERS: &[&str] = &["Segoe UI", "Segoe UI Symbol", "Segoe UI Emoji"];

pub struct Resolver {
    fallbacks: Vec<&'static str>,
}

impl Resolver {
    /// Chinese, Japanese and Korean share characters and draw them
    /// differently: the fonts of the user's own language come first.
    pub fn new(locale: &str) -> Self {
        let locale = locale.to_ascii_lowercase();
        let own = if locale.starts_with("ko") {
            KOREAN
        } else if ["zh-tw", "zh-hk", "zh-mo", "zh-hant"].iter().any(|l| locale.starts_with(l)) {
            TRADITIONAL
        } else if locale.starts_with("zh") {
            SIMPLIFIED
        } else {
            JAPANESE
        };
        let fallbacks = [own, JAPANESE, SIMPLIFIED, TRADITIONAL, KOREAN, OTHERS].concat();
        Self { fallbacks }
    }
}

impl usvg::FontResolver for Resolver {
    fn select_font(&self, font: &Font) -> Option<FontKey> {
        let mut families: Vec<fontdb::Family> = font
            .families()
            .iter()
            .map(|family| match family {
                FontFamily::Serif => fontdb::Family::Serif,
                FontFamily::SansSerif => fontdb::Family::SansSerif,
                FontFamily::Cursive => fontdb::Family::Cursive,
                FontFamily::Fantasy => fontdb::Family::Fantasy,
                FontFamily::Monospace => fontdb::Family::Monospace,
                FontFamily::Named(name) if name == "system-ui" => fontdb::Family::Name("Segoe UI"),
                FontFamily::Named(name) => fontdb::Family::Name(name),
            })
            .collect();
        families.push(fontdb::Family::Serif);
        INSTALLED.key(INSTALLED.query(&families, font)?)
    }

    fn select_fallback(&self, c: char, font: &Font, used: &[FontKey]) -> Option<FontKey> {
        let usable = |id: fontdb::ID| {
            let key = INSTALLED.key(id)?;
            (!used.contains(&key) && INSTALLED.draws(id, c)).then_some(key)
        };
        self.fallbacks
            .iter()
            .filter_map(|name| INSTALLED.query(&[fontdb::Family::Name(name)], font))
            .find_map(usable)
            .or_else(|| INSTALLED.ids.iter().copied().find_map(usable))
    }

    fn load(&self, key: FontKey) -> Option<FontData> {
        let id = INSTALLED.id(key)?;
        INSTALLED.db.with_face_data(id, |data, index| FontData {
            data: Arc::new(data.to_vec()),
            index,
        })
    }
}
