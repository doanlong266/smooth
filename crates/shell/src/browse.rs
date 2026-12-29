//! Start's local folder browser. Only enumerate the directory the user opened.
use crate::app::App;
use crate::jobs::{self, Msg};
use crate::state::{Act, Field, What};
use crate::views::topic;
use smooth_platform::{apps::UserFolder, util};
use std::cmp::Reverse;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::Path;
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM};

// Bound the scroll surface and accessibility tree even for very large Downloads folders.
const PER_PAGE: usize = 60;

pub struct Entry {
    pub name: String,
    pub path: String,
    pub directory: bool,
    pub size: u64,
    pub modified: u64,
}

impl Entry {
    pub fn action(&self) -> Act {
        if self.directory { Act::EnterFolder(self.path.clone()) } else { Act::Url(self.path.clone()) }
    }
}

pub struct Folder {
    pub root: UserFolder,
    pub trail: Vec<String>,
    pub entries: Option<io::Result<Vec<Entry>>>,
    pub page: usize,
    matches: Vec<usize>,
}

impl Folder {
    pub fn new(root: UserFolder) -> Self {
        Self { root, trail: vec![], entries: None, page: 0, matches: vec![] }
    }

    pub fn loaded(&mut self, result: io::Result<Vec<Entry>>, query: &str) {
        self.entries = Some(result);
        self.filter(query);
    }

    pub fn filter(&mut self, query: &str) {
        self.page = 0;
        self.matches.clear();
        let query = query.trim().to_lowercase();
        if let Some(Ok(entries)) = &self.entries {
            for (index, item) in entries.iter().enumerate() {
                if query.is_empty() || item.name.to_lowercase().contains(&query) {
                    self.matches.push(index);
                }
            }
        }
    }

    pub fn count(&self) -> usize {
        self.matches.len()
    }

    pub fn pages(&self) -> usize {
        self.count().div_ceil(PER_PAGE)
    }

    pub fn rows(&self) -> impl Iterator<Item = &Entry> {
        let entries = self.entries.as_ref().and_then(|result| result.as_ref().ok());
        self.matches.iter().skip(self.page * PER_PAGE).take(PER_PAGE).filter_map(move |&i| entries?.get(i))
    }
}

fn read(path: &Path, root: UserFolder, turn: u64) -> io::Result<Vec<Entry>> {
    let mut items = Vec::new();
    for item in std::fs::read_dir(path)? {
        if !jobs::FOLDER.counts(turn) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let item = item?;
        let Ok(info) = item.metadata() else { continue };
        let attrs = info.file_attributes();
        if attrs & (FILE_ATTRIBUTE_SYSTEM.0 | FILE_ATTRIBUTE_HIDDEN.0) != 0 {
            continue;
        }
        let Ok(path) = item.path().into_os_string().into_string() else { continue };
        let name = item.file_name().to_string_lossy().into_owned();
        if !name.eq_ignore_ascii_case("desktop.ini") {
            items.push(Entry {
                name, path, directory: attrs & FILE_ATTRIBUTE_DIRECTORY.0 != 0,
                size: info.file_size(), modified: info.last_write_time(),
            });
        }
    }
    items.sort_by_cached_key(|e| {
        let newest = root == UserFolder::Downloads && !e.directory;
        (!e.directory, Reverse(if newest { e.modified } else { 0 }), e.name.to_lowercase())
    });
    Ok(items)
}

impl App {
    pub fn clear_folder(&mut self) {
        jobs::FOLDER.next();
        self.st.folder = None;
        self.st.drafts.remove(&Field::Folder);
    }

    pub fn browse(&mut self, folder: Folder) {
        if self.panel() != Some(&What::Start) {
            return;
        }
        self.st.folder = Some(folder);
        self.st.drafts.insert(Field::Folder, Default::default());
        self.set_field(Some(Field::Folder));
        self.refresh_folder();
    }

    pub fn folder_back(&mut self) {
        let Some(mut folder) = self.st.folder.take() else { return };
        if folder.trail.pop().is_some() {
            self.browse(folder);
        } else {
            self.clear_folder();
            self.show_focus(None);
            self.set_field(Some(Field::Search));
            self.dirty |= topic::VIEW | topic::EDIT | topic::SEARCH;
        }
    }

    pub fn refresh_folder(&mut self) {
        let Some(folder) = &mut self.st.folder else { return };
        let root = folder.root;
        let child = folder.trail.last().cloned();
        folder.entries = None;
        folder.matches.clear();
        folder.page = 0;
        let turn = jobs::FOLDER.next();
        let link = self.link.clone();
        util::thread("start folder", move || {
            let path = child.unwrap_or_else(|| root.target());
            let result = read(Path::new(&path), root, turn);
            if jobs::FOLDER.counts(turn) {
                link.send(Msg::Folder(turn, result));
            }
        });
        self.show_focus(None);
        self.dirty |= topic::VIEW | topic::EDIT | topic::SEARCH;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_one_level_and_cancels_an_obsolete_request() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let turn = jobs::FOLDER.next();
        let entries = read(root, UserFolder::Desktop, turn).unwrap();
        let src = entries.iter().position(|e| e.name == "src").unwrap();
        let manifest = entries.iter().position(|e| e.name == "Cargo.toml").unwrap();
        assert!(src < manifest);
        assert!(matches!(entries[src].action(), Act::EnterFolder(p) if Path::new(&p) == root.join("src")));
        assert!(matches!(entries[manifest].action(), Act::Url(p) if Path::new(&p) == root.join("Cargo.toml")));
        assert!(!entries.iter().any(|e| e.name == "main.rs"));
        assert!(read(&root.join("Cargo.toml"), UserFolder::Downloads, turn).is_err());
        jobs::FOLDER.next();
        assert!(matches!(read(root, UserFolder::Desktop, turn), Err(e) if e.kind() == io::ErrorKind::Interrupted));
    }

    #[test]
    fn filter_includes_later_pages_and_handles_vietnamese_names() {
        let mut folder = Folder::new(UserFolder::Downloads);
        let entries = (0..=PER_PAGE).map(|n| Entry {
            name: format!("Tài liệu {n}"), path: format!(r"C:\Sample\{n}"), directory: false, size: 0, modified: 0,
        }).collect();
        folder.loaded(Ok(entries), "");
        assert_eq!(folder.pages(), 2);
        assert_eq!(folder.rows().count(), PER_PAGE);
        folder.page = 1;
        assert_eq!(folder.rows().count(), 1);
        folder.filter("  TÀI LIỆU 60 ");
        assert_eq!(folder.page, 0);
        assert_eq!(folder.rows().next().unwrap().name, "Tài liệu 60");
        folder.filter("missing");
        assert_eq!(folder.count(), 0);
        folder.loaded(Err(io::ErrorKind::PermissionDenied.into()), "");
        assert_eq!(folder.rows().count(), 0);
    }
}
