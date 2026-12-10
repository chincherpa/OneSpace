//! Drag & drop into the window: files and folders from Explorer, links from a browser.
//!
//! wry's built-in drop handler only accepts drags that carry file paths, so a link dragged
//! out of a browser was refused. It is switched off (`dragDropEnabled: false` in
//! tauri.conf.json) and replaced by this OLE drop target, which accepts both and reports to
//! the frontend through the `DRAG_EVENT` event. Positions are physical pixels relative to
//! the webview, like Tauri's own drag-drop events.

use crate::links::WebLink;
use serde::Serialize;

pub const DRAG_EVENT: &str = "onespace://drag-drop";

#[derive(Clone, Copy, Serialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DragEvent {
    Enter { position: Position },
    Over { position: Position },
    /// Either `paths` (files/folders) or `links`; files win if a drag carries both.
    Drop { position: Position, paths: Vec<String>, links: Vec<WebLink> },
    Leave,
}

#[cfg(windows)]
pub use win::install;

/// Other platforms keep no drop support (the app targets Windows).
#[cfg(not(windows))]
pub fn install(_window: &tauri::WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

#[cfg(windows)]
mod win {
    use super::{DragEvent, Position, DRAG_EVENT};
    use crate::links::{self, WebLink};
    use std::cell::Cell;
    use std::ffi::c_void;
    use tauri::{AppHandle, Emitter, Manager};
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller4;
    use windows::core::{implement, w, Interface, BOOL, PCWSTR};
    use windows::Win32::Foundation::{DRAGDROP_E_INVALIDHWND, HWND, LPARAM, POINT, POINTL};
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::System::Com::{CoTaskMemFree, IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
    use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::Win32::System::Ole::{
        IDropTarget, IDropTarget_Impl, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP, CF_UNICODETEXT,
        DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_NONE,
    };
    use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
    use windows::Win32::UI::Shell::{
        DragQueryFileW, IShellItemArray, SHCreateShellItemArrayFromDataObject, HDROP, SIGDN_FILESYSPATH,
    };
    use windows::Win32::UI::WindowsAndMessaging::EnumChildWindows;
    use windows_core::Ref;

    /// Replaces the webview's drop targets with ours. Runs on the main (UI) thread.
    pub fn install(window: &tauri::WebviewWindow) -> tauri::Result<()> {
        let app = window.app_handle().clone();
        window.with_webview(move |webview| unsafe {
            let controller = webview.controller();
            // Keep WebView2 from handling drops itself (it would navigate to a dropped file).
            if let Ok(c4) = controller.cast::<ICoreWebView2Controller4>() {
                let _ = c4.SetAllowExternalDrop(false);
            }
            let mut root = HWND::default();
            if controller.ParentWindow(&mut root).is_err() || root.is_invalid() {
                return;
            }
            // WebView2's own windows are children of the webview's container window.
            let mut register = |hwnd: HWND| {
                let target: IDropTarget = Target { root, app: app.clone(), effect: Cell::new(DROPEFFECT_NONE) }.into();
                if RevokeDragDrop(hwnd) != Err(DRAGDROP_E_INVALIDHWND.into()) {
                    // OLE keeps its own reference to the target.
                    let _ = RegisterDragDrop(hwnd, &target);
                }
            };
            register(root);
            let mut f: &mut dyn FnMut(HWND) = &mut register;
            unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
                let f = unsafe { &mut *(lparam.0 as *mut &mut dyn FnMut(HWND)) };
                f(hwnd);
                true.into()
            }
            let _ = EnumChildWindows(Some(root), Some(each), LPARAM(&mut f as *mut _ as isize));
        })
    }

    #[implement(IDropTarget)]
    struct Target {
        /// The webview's container window; positions are reported relative to it.
        root: HWND,
        app: AppHandle,
        /// Effect granted on enter; `NONE` if the drag carries nothing usable.
        effect: Cell<DROPEFFECT>,
    }

    impl Target {
        fn position(&self, pt: &POINTL) -> Position {
            let mut p = POINT { x: pt.x, y: pt.y };
            let _ = unsafe { ScreenToClient(self.root, &mut p) };
            Position { x: p.x, y: p.y }
        }

        fn emit(&self, e: DragEvent) {
            let _ = self.app.emit(DRAG_EVENT, e);
        }

        fn active(&self) -> bool {
            self.effect.get() != DROPEFFECT_NONE
        }
    }

    impl IDropTarget_Impl for Target_Impl {
        fn DragEnter(
            &self,
            data: Ref<'_, IDataObject>,
            _keys: MODIFIERKEYS_FLAGS,
            pt: &POINTL,
            effect: *mut DROPEFFECT,
        ) -> windows::core::Result<()> {
            let usable = data.as_ref().is_some_and(|d| unsafe { !file_paths(d).is_empty() || !web_links(d).is_empty() });
            // Never MOVE: the original must stay where it is. COPY or LINK only, as the source allows.
            let allowed = unsafe { *effect };
            let granted = if !usable {
                DROPEFFECT_NONE
            } else if allowed.0 & DROPEFFECT_COPY.0 != 0 {
                DROPEFFECT_COPY
            } else if allowed.0 & DROPEFFECT_LINK.0 != 0 {
                DROPEFFECT_LINK
            } else {
                DROPEFFECT_NONE
            };
            self.effect.set(granted);
            unsafe { *effect = granted };
            if self.active() {
                self.emit(DragEvent::Enter { position: self.position(pt) });
            }
            Ok(())
        }

        fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            if self.active() {
                self.emit(DragEvent::Over { position: self.position(pt) });
            }
            unsafe { *effect = self.effect.get() };
            Ok(())
        }

        fn DragLeave(&self) -> windows::core::Result<()> {
            if self.active() {
                self.emit(DragEvent::Leave);
            }
            self.effect.set(DROPEFFECT_NONE);
            Ok(())
        }

        fn Drop(
            &self,
            data: Ref<'_, IDataObject>,
            _keys: MODIFIERKEYS_FLAGS,
            pt: &POINTL,
            effect: *mut DROPEFFECT,
        ) -> windows::core::Result<()> {
            if self.active() {
                let (paths, links) = match data.as_ref() {
                    Some(d) => unsafe {
                        let paths = file_paths(d);
                        let links = if paths.is_empty() { web_links(d) } else { vec![] };
                        (paths, links)
                    },
                    None => (vec![], vec![]),
                };
                self.emit(DragEvent::Drop { position: self.position(pt), paths, links });
            }
            unsafe { *effect = self.effect.get() };
            self.effect.set(DROPEFFECT_NONE);
            Ok(())
        }
    }

    fn format(cf: u16) -> FORMATETC {
        FORMATETC {
            cfFormat: cf,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        }
    }

    fn registered(name: PCWSTR) -> u16 {
        unsafe { RegisterClipboardFormatW(name) as u16 }
    }

    /// Raw bytes of an HGLOBAL clipboard format, if the drag offers it.
    unsafe fn bytes(data: &IDataObject, cf: u16) -> Option<Vec<u8>> {
        if cf == 0 {
            return None;
        }
        unsafe {
            let mut medium = data.GetData(&format(cf)).ok()?;
            let h = medium.u.hGlobal;
            let ptr = GlobalLock(h) as *const u8;
            let out = (!ptr.is_null()).then(|| std::slice::from_raw_parts(ptr, GlobalSize(h)).to_vec());
            if !ptr.is_null() {
                let _ = GlobalUnlock(h);
            }
            ReleaseStgMedium(&mut medium);
            out
        }
    }

    /// UTF-16 text up to the first NUL.
    fn utf16(b: &[u8]) -> String {
        let units: Vec<u16> = b
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&u| u != 0)
            .collect();
        String::from_utf16_lossy(&units)
    }

    /// File-system paths of the dragged items (Explorer, desktop, file dialogs).
    unsafe fn file_paths(data: &IDataObject) -> Vec<String> {
        let mut out = vec![];
        unsafe {
            if let Ok(mut medium) = data.GetData(&format(CF_HDROP.0)) {
                let hdrop = HDROP(medium.u.hGlobal.0 as *mut c_void);
                for i in 0..DragQueryFileW(hdrop, u32::MAX, None) {
                    let len = DragQueryFileW(hdrop, i, None) as usize;
                    let mut buf = vec![0u16; len + 1];
                    DragQueryFileW(hdrop, i, Some(&mut buf));
                    out.push(String::from_utf16_lossy(&buf[..len]));
                }
                ReleaseStgMedium(&mut medium);
            }
            if !out.is_empty() {
                return out;
            }
            // Explorer cannot build CF_HDROP when a path is 260+ characters; shell items have no limit.
            // Items without a file-system path (virtual files, e.g. a browser's link) are skipped.
            if let Ok(items) = SHCreateShellItemArrayFromDataObject::<_, IShellItemArray>(data) {
                for i in 0..items.GetCount().unwrap_or(0) {
                    let Ok(item) = items.GetItemAt(i) else { continue };
                    let Ok(name) = item.GetDisplayName(SIGDN_FILESYSPATH) else { continue };
                    out.push(String::from_utf16_lossy(name.as_wide()));
                    CoTaskMemFree(Some(name.0 as *const c_void));
                }
            }
        }
        out
    }

    /// Links dragged from a browser (address bar, tab, link on a page) or URL text.
    unsafe fn web_links(data: &IDataObject) -> Vec<WebLink> {
        unsafe {
            // Firefox: URL and title, possibly several links (multiple tabs).
            if let Some(b) = bytes(data, registered(w!("text/x-moz-url"))) {
                let v = links::parse_moz_url(&utf16(&b));
                if !v.is_empty() {
                    return v;
                }
            }
            // Chrome/Edge name the link's virtual .url file after the page.
            let title = bytes(data, registered(w!("FileGroupDescriptorW"))).and_then(|b| descriptor_title(&b));
            if let Some(url) = bytes(data, registered(w!("UniformResourceLocatorW"))).and_then(|b| links::web_url(&utf16(&b))) {
                return vec![WebLink { url, title }];
            }
            bytes(data, CF_UNICODETEXT.0)
                .map(|b| links::links_from_text(&utf16(&b), title))
                .unwrap_or_default()
        }
    }

    /// File name in a FILEGROUPDESCRIPTORW holding exactly one file: `cItems` (4 bytes),
    /// then FILEDESCRIPTORW whose `cFileName[260]` starts at byte 72.
    fn descriptor_title(b: &[u8]) -> Option<String> {
        const NAME: usize = 4 + 72;
        let count = u32::from_le_bytes(b.get(..4)?.try_into().ok()?);
        if count != 1 {
            return None;
        }
        links::title_from_file_name(&utf16(b.get(NAME..(NAME + 520).min(b.len()))?))
    }
}
