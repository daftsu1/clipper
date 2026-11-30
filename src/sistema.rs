// Funciones de Windows que antes se hacían lanzando PowerShell o reg.exe en segundo plano.
// Llamar a la API directamente es más rápido y, sobre todo, evita que los antivirus vean un programa sin firma
// abriendo PowerShell oculto y escribiendo en la clave de inicio (patrón típico de malware).

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GlobalFree, ERROR_FILE_NOT_FOUND, HANDLE, HWND, POINT};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_HDROP, DROPEFFECT_COPY};
use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ};
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, SHFileOperationW, ShellExecuteW, DROPFILES, FOF_ALLOWUNDO, FOF_NOCONFIRMATION,
    FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FO_DELETE, SHFILEOPSTRUCTW, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, SetForegroundWindow, HWND_MESSAGE, SW_SHOWNORMAL, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP};

/// Texto UTF-16 terminado en cero.
fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

// ---------- GPU ----------

/// Nombres de las tarjetas gráficas (DXGI), sin el adaptador por software de Windows.
pub fn gpu_names() -> Vec<String> {
    let mut names = Vec::new();
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return names };
    for i in 0.. {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(i) }) else { break };
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else { continue };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..len]).trim().to_string();
        // Un mismo adaptador puede aparecer dos veces (por ejemplo con varias salidas); se deja uno.
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

// ---------- Registro (inicio con Windows) ----------

const RUN_SUBKEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

/// Valor de texto `name` de la clave Run del usuario actual, si existe.
pub fn run_value(name: &str) -> Option<String> {
    let name = HSTRING::from(name);
    let mut bytes = 0u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_SUBKEY, &name, RRF_RT_REG_SZ, None, None, Some(&mut bytes)) };
    if r.is_err() || bytes == 0 {
        return None;
    }
    let mut buf = vec![0u16; (bytes as usize).div_ceil(2)];
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_SUBKEY, &name, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut c_void), Some(&mut bytes)) };
    if r.is_err() {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// Crea o reemplaza el valor `name` de la clave Run del usuario actual.
pub fn set_run_value(name: &str, data: &str) -> Result<(), String> {
    let d = wide(data);
    let r = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN_SUBKEY, &HSTRING::from(name), REG_SZ.0, Some(d.as_ptr() as *const c_void), (d.len() * 2) as u32) };
    r.ok().map_err(|e| format!("no se pudo escribir la clave de inicio: {}", e.message()))
}

/// Borra el valor `name` de la clave Run del usuario actual (no es error si no existía).
pub fn delete_run_value(name: &str) -> Result<(), String> {
    let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_SUBKEY, &HSTRING::from(name)) };
    if r.is_ok() || r == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(format!("no se pudo borrar la clave de inicio: {}", r.to_hresult().message()))
    }
}

// ---------- Papelera ----------

/// Envía un archivo a la Papelera de reciclaje, sin diálogos. Si esa unidad no tiene Papelera, Windows pregunta
/// antes de borrarlo definitivamente (FOF_WANTNUKEWARNING): Clipper nunca borra para siempre sin avisar.
pub fn to_recycle_bin(path: &Path) -> Result<(), String> {
    // pFrom es una lista de rutas terminada en doble cero.
    let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
    from.extend([0, 0]);
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING).0 as u16,
        ..Default::default()
    };
    let r = unsafe { SHFileOperationW(&mut op) };
    if r == 0 && !op.fAnyOperationsAborted.as_bool() && !path.exists() {
        Ok(())
    } else if op.fAnyOperationsAborted.as_bool() {
        Err("cancelado".into())
    } else {
        Err(format!("no se pudo mover a la papelera (código {r:#x})"))
    }
}

// ---------- Portapapeles ----------

/// Ventana invisible que solo existe para poseer el portapapeles o servir de dueña a un diálogo.
struct HiddenWindow(HWND);

impl HiddenWindow {
    fn message_only() -> Option<Self> {
        let h = unsafe { CreateWindowExW(Default::default(), w!("STATIC"), w!(""), Default::default(), 0, 0, 0, 0, HWND_MESSAGE, None, None, None) };
        h.ok().map(Self)
    }
    /// Ventana sin tamaño y siempre encima: hace que el diálogo de carpetas aparezca delante del navegador.
    fn topmost_owner() -> Option<Self> {
        let h = unsafe { CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w!("STATIC"), w!("Clipper"), WS_POPUP, 0, 0, 0, 0, None, None, None, None) };
        h.ok().map(Self)
    }
}

impl Drop for HiddenWindow {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// Deja un bloque de memoria global con `bytes` en el portapapeles con el formato `fmt`.
unsafe fn put_clipboard(fmt: u32, bytes: &[u8]) -> Result<(), String> {
    let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(|e| e.message())?;
    let p = GlobalLock(h) as *mut u8;
    if p.is_null() {
        let _ = GlobalFree(h);
        return Err("GlobalLock".into());
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
    let _ = GlobalUnlock(h);
    match SetClipboardData(fmt, HANDLE(h.0)) {
        Ok(_) => Ok(()), // ahora la memoria es del portapapeles
        Err(e) => {
            let _ = GlobalFree(h);
            Err(e.message())
        }
    }
}

/// Copia un archivo al portapapeles como lo hace el Explorador (Ctrl+C): se puede pegar en Discord, en una carpeta, etc.
pub fn copy_file_to_clipboard(path: &Path) -> Result<(), String> {
    // CF_HDROP: estructura DROPFILES seguida de la lista de rutas en UTF-16, terminada en doble cero.
    let header = std::mem::size_of::<DROPFILES>();
    let df = DROPFILES { pFiles: header as u32, pt: POINT::default(), fNC: false.into(), fWide: true.into() };
    let mut data = unsafe { std::slice::from_raw_parts(&df as *const DROPFILES as *const u8, header) }.to_vec();
    for c in path.as_os_str().encode_wide().chain([0, 0]) {
        data.extend_from_slice(&c.to_le_bytes());
    }
    let owner = HiddenWindow::message_only().ok_or("no se pudo crear la ventana del portapapeles")?;
    unsafe {
        OpenClipboard(owner.0).map_err(|e| format!("portapapeles ocupado: {}", e.message()))?;
        let r = (|| {
            EmptyClipboard().map_err(|e| e.message())?;
            put_clipboard(CF_HDROP.0 as u32, &data)?;
            // «Copiar» (no «cortar») al pegar en el Explorador.
            let effect = RegisterClipboardFormatW(w!("Preferred DropEffect"));
            put_clipboard(effect, &DROPEFFECT_COPY.0.to_le_bytes())
        })();
        let _ = CloseClipboard();
        r
    }
}

// ---------- Elegir carpeta ----------

/// Diálogo estándar de Windows para elegir una carpeta. Devuelve None si se cancela.
pub fn pick_folder(initial: &str) -> Option<String> {
    // El diálogo necesita COM en un hilo STA propio (el servidor web atiende cada petición en su hilo).
    std::thread::spawn({
        let initial = initial.to_string();
        move || unsafe {
            let co = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
            let r = pick_folder_sta(&initial);
            if co.is_ok() {
                CoUninitialize();
            }
            r
        }
    })
    .join()
    .ok()
    .flatten()
}

unsafe fn pick_folder_sta(initial: &str) -> Option<String> {
    let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
    let opts = dlg.GetOptions().ok()?;
    dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
    let _ = dlg.SetTitle(w!("Carpeta de clips"));
    if !initial.is_empty() && Path::new(initial).is_dir() {
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(initial), None) {
            let _ = dlg.SetFolder(&item);
        }
    }
    let owner = HiddenWindow::topmost_owner();
    let hwnd = owner.as_ref().map(|o| o.0).unwrap_or_default();
    if !hwnd.is_invalid() {
        let _ = SetForegroundWindow(hwnd);
    }
    dlg.Show(hwnd).ok()?; // error = cancelado
    let item = dlg.GetResult().ok()?;
    let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
    let s = p.to_string().ok();
    CoTaskMemFree(Some(p.0 as *const c_void));
    s.filter(|s| !s.is_empty())
}

// ---------- Abrir con el programa por defecto ----------

/// Abre una URL o un archivo con el programa predeterminado de Windows (sin pasar por cmd.exe).
pub fn shell_open(target: &str) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_de_gpu_limpios() {
        // En una máquina virtual (como los runners de GitHub) el único adaptador puede ser el «Basic Render Driver»
        // sin la marca de software; pick_for_gpus lo descarta por nombre. Aquí solo se exige que los nombres vengan limpios.
        let g = gpu_names();
        assert!(g.iter().all(|n| !n.is_empty() && n.trim() == n && !n.contains('\0')), "{g:?}");
    }

    // Las siguientes tocan el sistema del usuario (registro, Papelera, portapapeles): se ejecutan a mano con
    // `cargo test -- --ignored`.

    #[test]
    #[ignore]
    fn registro_run_crear_leer_borrar() {
        let n = "ClipperPruebaAutomatica";
        let _ = delete_run_value(n);
        assert_eq!(run_value(n), None);
        set_run_value(n, r#""C:\Ruta con espacios\clipper.exe" --background"#).unwrap();
        assert_eq!(run_value(n).as_deref(), Some(r#""C:\Ruta con espacios\clipper.exe" --background"#));
        delete_run_value(n).unwrap();
        assert_eq!(run_value(n), None);
        delete_run_value(n).unwrap(); // borrar lo que no existe no es error
    }

    #[test]
    #[ignore]
    fn papelera() {
        let f = std::env::temp_dir().join("clipper prueba papelera ñ.txt");
        std::fs::write(&f, "prueba").unwrap();
        to_recycle_bin(&f).unwrap();
        assert!(!f.exists());
    }

    #[test]
    #[ignore]
    fn portapapeles_archivo() {
        let f = std::env::temp_dir().join("clipper prueba portapapeles ñ.txt");
        std::fs::write(&f, "prueba").unwrap();
        copy_file_to_clipboard(&f).unwrap();
    }
}