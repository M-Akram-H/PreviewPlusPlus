//! Paths of files as other programs write them.
//!
//! The app puts a `/` between the parts on every system: `/home/me/a.pdf` and `C:/Users/me/a.pdf`.

use crate::file::is_absolute;

/// Whether an absolute path is one of Windows: `C:/Users`, or `//server/share`.
pub fn is_of_windows(path: &str) -> bool {
    path.starts_with("//") || (is_absolute(path) && !path.starts_with('/'))
}

/// The way the system itself writes the path, for whoever copies it.
pub fn native(path: &str) -> String {
    if is_of_windows(path) { path.replace('/', r"\") } else { path.to_owned() }
}

/// `file:///home/me` and `file:///C:/Users`. Letters that addresses cannot have stay as they are.
pub fn file_address(path: &str) -> String {
    match path {
        _ if path.starts_with("//") => format!("file:{path}"),
        _ if path.starts_with('/') => format!("file://{path}"),
        _ => format!("file:///{path}"),
    }
}

/// The path in such an address. It may name the computer it is on.
pub fn path_in(address: &str) -> Option<&str> {
    let rest = address.strip_prefix("file://")?;
    let path = &rest[rest.find('/')?..];
    Some(if is_of_windows(&path[1..]) { &path[1..] } else { path })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_lead_to_files_on_both_systems() {
        for (path, address) in
            [("/home/me/a b.pdf", "file:///home/me/a b.pdf"), ("C:/Users/me/a.pdf", "file:///C:/Users/me/a.pdf")]
        {
            assert_eq!(file_address(path), address);
            assert_eq!(path_in(address), Some(path));
        }
        assert_eq!(file_address("//server/share/a.pdf"), "file://server/share/a.pdf");
        assert_eq!(path_in("file://laptop/home/me"), Some("/home/me"));
        assert_eq!((path_in("https://example.com/a"), path_in("file://")), (None, None));
    }

    #[test]
    fn only_windows_wants_backslashes() {
        assert_eq!(native("C:/Users/me/a.pdf"), r"C:\Users\me\a.pdf");
        assert_eq!(native("//server/share"), r"\\server\share");
        assert_eq!(native("/home/me/a.pdf"), "/home/me/a.pdf");
        assert_eq!(native("Notes/a.pdf"), "Notes/a.pdf", "a place inside of a workspace");
    }
}
