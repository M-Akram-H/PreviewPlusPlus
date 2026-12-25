//! Works out which page an outline entry or a link leads to.

use lopdf::{Dictionary, Document, Object, ObjectId};
use std::collections::HashMap;

/// How deep a tree of names may nest before it is taken for a loop.
const MAX_DEPTH: usize = 32;

/// A place in the document, in the page's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Destination {
    pub page: usize,
    /// A link can leave these open.
    pub left: Option<f64>,
    pub top: Option<f64>,
}

pub struct Destinations<'a> {
    document: &'a Document,
    page_numbers: HashMap<ObjectId, usize>,
}

impl<'a> Destinations<'a> {
    pub fn new(document: &'a Document) -> Self {
        let page_numbers = document.page_iter().enumerate().map(|(index, id)| (id, index)).collect();
        Self { document, page_numbers }
    }

    /// `entry` names its page directly, by a named destination, or through a "go to" action. Other
    /// actions open websites and files, or run something.
    pub fn of(&self, entry: &Dictionary) -> Option<Destination> {
        let action = entry.get_deref(b"A", self.document).ok().and_then(|action| action.as_dict().ok());
        if action.is_some_and(|action| action.get(b"S").and_then(Object::as_name).is_ok_and(|kind| kind != b"GoTo")) {
            return None;
        }
        let destination =
            entry.get_deref(b"Dest", self.document).ok().or_else(|| action?.get_deref(b"D", self.document).ok())?;
        match destination {
            Object::String(name, _) | Object::Name(name) => self.explicit(self.named(name)?),
            explicit => self.explicit(explicit),
        }
    }

    fn explicit(&self, destination: &Object) -> Option<Destination> {
        let parts = match destination {
            Object::Dictionary(dict) => dict.get_deref(b"D", self.document).ok()?,
            other => other,
        };
        let parts = parts.as_array().ok()?;
        let page = *self.page_numbers.get(&parts.first()?.as_reference().ok()?)?;
        let number = |at: usize| Some(self.document.dereference(parts.get(at)?).ok()?.1.as_float().ok()?.into());
        let (left, top) = match parts.get(1).and_then(|kind| kind.as_name().ok()) {
            Some(b"XYZ") => (number(2), number(3)),
            Some(b"FitH" | b"FitBH") => (None, number(2)),
            Some(b"FitV" | b"FitBV") => (number(2), None),
            Some(b"FitR") => (number(2), number(5)),
            _ => (None, None),
        };
        Some(Destination { page, left, top })
    }

    fn named(&self, name: &[u8]) -> Option<&'a Object> {
        let catalog = self.document.catalog().ok()?;
        let old_style = catalog.get_deref(b"Dests", self.document).ok().and_then(|dests| dests.as_dict().ok());
        if let Some(found) = old_style.and_then(|dests| dests.get_deref(name, self.document).ok()) {
            return Some(found);
        }
        let names = catalog.get_deref(b"Names", self.document).ok()?.as_dict().ok()?;
        self.search(names.get_deref(b"Dests", self.document).ok()?.as_dict().ok()?, name, 0)
    }

    fn search(&self, node: &'a Dictionary, name: &[u8], depth: usize) -> Option<&'a Object> {
        if depth > MAX_DEPTH {
            return None;
        }
        if let Ok(names) = node.get_deref(b"Names", self.document).and_then(Object::as_array) {
            for pair in names.as_chunks::<2>().0 {
                if pair[0].as_str().is_ok_and(|key| key == name) {
                    return self.document.dereference(&pair[1]).ok().map(|(_, value)| value);
                }
            }
        }
        let kids = node.get_deref(b"Kids", self.document).and_then(Object::as_array).ok()?;
        kids.iter().find_map(|kid| {
            let kid = self.document.dereference(kid).ok()?.1.as_dict().ok()?;
            self.search(kid, name, depth + 1)
        })
    }
}
