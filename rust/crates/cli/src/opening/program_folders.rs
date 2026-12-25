//! Lets Windows find `ppp` in every terminal. The installer calls this, because it can read only the
//! first 1024 letters of the list of folders and would lose the rest.

/// `list` with `folder` at its end, unless it is in there already.
#[cfg_attr(not(windows), allow(dead_code))]
fn with(list: &str, folder: &str) -> String {
    if list.split(';').any(|known| is_same(known, folder)) {
        return list.to_owned();
    }
    match list.chars().last() {
        None => folder.to_owned(),
        // Windows' own list ends like this, and does so again once the folder is gone.
        Some(';') => format!("{list}{folder};"),
        Some(_) => format!("{list};{folder}"),
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn without(list: &str, folder: &str) -> String {
    list.split(';').filter(|known| !is_same(known, folder)).collect::<Vec<_>>().join(";")
}

fn is_same(known: &str, folder: &str) -> bool {
    let plain = |folder: &str| folder.trim().trim_matches('"').trim_end_matches('\\').to_lowercase();
    plain(known) == plain(folder)
}

/// Adds the folder of this program to those of the user, or takes it out of them.
#[cfg(windows)]
pub fn change(is_wanted: bool) -> anyhow::Result<()> {
    use anyhow::Context;
    let program = std::env::current_exe()?;
    // Written as Windows writes it, with `\\`.
    let folder = program.parent().context("A program is in a folder")?.display().to_string();
    let key = windows_registry::CURRENT_USER.create("Environment")?;
    // Someone who has no such list yet gets one. If it cannot be read, it stays as it is.
    let has_list = key.values()?.any(|(name, _)| name.eq_ignore_ascii_case("Path"));
    let list = if has_list { key.get_string("Path")? } else { String::new() };
    let new = if is_wanted { with(&list, &folder) } else { without(&list, &folder) };
    if new != list {
        // With this type `%USERPROFILE%` keeps its meaning.
        key.set_expand_string("Path", &new)?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn change(_: bool) -> anyhow::Result<()> {
    anyhow::bail!("Only the installer for Windows needs this.")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: &str = r"C:\Users\Ada\AppData\Local\Programs\Preview++";

    #[test]
    fn the_folder_comes_and_goes_and_others_stay() {
        for list in ["", r"C:\Tools", r"C:\Tools;", r"%USERPROFILE%\bin;C:\Tools"] {
            let new = with(list, FOLDER);
            assert!(new.split(';').any(|folder| folder == FOLDER), "{new}");
            assert_eq!(with(&new, FOLDER), new, "only once");
            assert_eq!(without(&new, FOLDER), list);
        }
        assert_eq!(with(r"C:\Tools;", FOLDER), format!(r"C:\Tools;{FOLDER};"));
    }

    #[test]
    fn other_ways_to_write_a_folder_count_as_well() {
        let list = format!("a;\"{}\\\";b", FOLDER.to_uppercase());
        assert_eq!(with(&list, FOLDER), list);
        assert_eq!(without(&list, FOLDER), "a;b");
        assert_eq!(without("a;;b", FOLDER), "a;;b");
    }
}
