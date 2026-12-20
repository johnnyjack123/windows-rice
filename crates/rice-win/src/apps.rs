//! The apps of the Start menu (`shell:AppsFolder`): packaged and classic apps
//! alike, the same list Windows' own "All apps" view shows.

use crate::com::ComGuard;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN,
    SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};

/// Every entry as (parsing name, display name), unfiltered and unsorted. The
/// parsing name is what `shell:AppsFolder\<name>` starts
/// ([`crate::shell::open_app`]) and what [`crate::processes::app_icon_rgba`] reads.
pub fn list() -> windows::core::Result<Vec<(String, String)>> {
    let _com = ComGuard::sta();
    let mut entries = Vec::new();
    // SAFETY: COM is initialised for this thread; every interface is released on drop.
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut slot = [None];
            let mut fetched = 0;
            items.Next(&mut slot, Some(&mut fetched))?;
            let Some(item) = slot[0].take().filter(|_| fetched == 1) else {
                break;
            };
            if let (Some(id), Some(name)) = (display_name(&item, SIGDN_PARENTRELATIVEPARSING), display_name(&item, SIGDN_NORMALDISPLAY)) {
                entries.push((id, name));
            }
        }
    }
    Ok(entries)
}

/// # Safety
/// COM must be initialised on the calling thread.
unsafe fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    // SAFETY: the returned string is owned by us and freed right after copying.
    unsafe {
        let raw = item.GetDisplayName(kind).ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_the_start_menu() {
        let entries = list().expect("apps folder");
        // Every Windows install has File Explorer in the Start menu.
        assert!(entries.iter().any(|(id, _)| id.eq_ignore_ascii_case("Microsoft.Windows.Explorer")), "{entries:?}");
        assert!(entries.iter().all(|(id, name)| !id.is_empty() && !name.is_empty()));
    }
}
