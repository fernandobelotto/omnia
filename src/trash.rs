// Moves a folder to the Windows Recycle Bin. If Windows would delete it for good instead, the move is cancelled.
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use windows::core::{implement, Ref, Result as Win, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::E_ABORT;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::*;

/// "Will go to the Recycle Bin", in the flags Windows sends before each item.
const RECYCLES: u32 = 0x80;

#[derive(Default)]
struct Seen {
    refused: Cell<bool>,
    in_bin: Cell<bool>,
    error: Cell<i32>,
}
#[implement(IFileOperationProgressSink)]
struct Sink(Rc<Seen>);

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Sink_Impl {
    fn PreDeleteItem(&self, flags: u32, _: Ref<IShellItem>) -> Win<()> {
        if flags & RECYCLES == 0 {
            self.0.refused.set(true);
            return Err(E_ABORT.into());
        }
        Ok(())
    }
    fn PostDeleteItem(&self, _: u32, _: Ref<IShellItem>, r: HRESULT, new: Ref<IShellItem>) -> Win<()> {
        if r.is_err() {
            self.0.error.set(r.0);
        }
        self.0.in_bin.set(r.is_ok() && !new.is_null());
        Ok(())
    }
    fn StartOperations(&self) -> Win<()> { Ok(()) }
    fn FinishOperations(&self, _: HRESULT) -> Win<()> { Ok(()) }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn UpdateProgress(&self, _: u32, _: u32) -> Win<()> { Ok(()) }
    fn ResetTimer(&self) -> Win<()> { Ok(()) }
    fn PauseTimer(&self) -> Win<()> { Ok(()) }
    fn ResumeTimer(&self) -> Win<()> { Ok(()) }
}

fn run(p: &Path, seen: &Rc<Seen>) -> Win<()> {
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOperationFlags(FOFX_RECYCLEONDELETE | FOFX_ADDUNDORECORD | FOFX_EARLYFAILURE | FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOF_SILENT | FOF_NOERRORUI)?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None)?;
        let sink: IFileOperationProgressSink = Sink(seen.clone()).into();
        op.DeleteItem(&item, &sink)?;
        op.PerformOperations()
    }
}
/// Only says it worked when the folder is in the Recycle Bin and no longer in its place.
pub fn recycle(p: &Path) -> Result<(), String> {
    let p = p.to_path_buf();
    // The shell needs a thread of its own, set up the way it expects.
    std::thread::spawn(move || {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let seen = Rc::new(Seen::default());
        let r = run(&p, &seen);
        if com {
            unsafe { CoUninitialize() };
        }
        if seen.refused.get() {
            return Err(tr!("Windows cannot send this folder to the Recycle Bin. Nothing was deleted.", "O Windows não consegue mandar esta pasta para a Lixeira. Nada foi apagado."));
        }
        if seen.in_bin.get() && !p.exists() {
            return Ok(());
        }
        let code = r.err().map_or(seen.error.get(), |e| e.code().0);
        Err(tr!("Windows did not move it. A file in it may be open in another program (code {code:08X}).", "O Windows não moveu. Algum arquivo dela pode estar aberto em outro programa (código {code:08X})."))
    }).join().unwrap_or_else(|_| Err(tr!("Windows did not move it.", "O Windows não moveu.")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_folder_in_use_stays_whole() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = std::env::temp_dir().join(format!("omnia-trash-{}", std::process::id()));
        std::fs::create_dir_all(d.join("sub")).unwrap();
        for f in ["a.txt", "sub/b.txt", "z.txt"] {
            std::fs::write(d.join(f), "x").unwrap();
        }
        let open = std::fs::OpenOptions::new().read(true).share_mode(1).open(d.join("sub/b.txt")).unwrap();
        assert!(super::recycle(&d).is_err());
        assert!(d.join("a.txt").exists() && d.join("sub/b.txt").exists() && d.join("z.txt").exists());
        drop(open);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
