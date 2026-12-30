//! Garante uma instância única do Discko. A segunda abertura traz a primeira para frente e sai.

#[cfg(unix)]
use std::path::PathBuf;

pub struct InstanceGuard {
    #[cfg(windows)]
    handle: *mut std::ffi::c_void,
    #[cfg(unix)]
    sock_path: PathBuf,
}

#[cfg(windows)]
unsafe impl Send for InstanceGuard {}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            if !self.handle.is_null() {
                CloseHandle(self.handle);
            }
        }
        #[cfg(unix)]
        {
            let _ = std::fs::remove_file(&self.sock_path);
        }
    }
}

/// Tenta assumir como instância principal.
/// Retorna `None` se outra instância já estiver aberta (e pede para ela aparecer).
pub fn acquire(on_activate: impl Fn() + Send + Sync + 'static) -> Option<InstanceGuard> {
    #[cfg(windows)]
    {
        let _ = on_activate;
        acquire_windows()
    }
    #[cfg(unix)]
    {
        acquire_unix(on_activate)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = on_activate;
        Some(InstanceGuard {})
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(
        lp_mutex_attributes: *mut std::ffi::c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> *mut std::ffi::c_void;
    fn GetLastError() -> u32;
    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> *mut std::ffi::c_void;
    fn ShowWindow(h_wnd: *mut std::ffi::c_void, n_cmd_show: i32) -> i32;
    fn IsIconic(h_wnd: *mut std::ffi::c_void) -> i32;
    fn SetForegroundWindow(h_wnd: *mut std::ffi::c_void) -> i32;
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn acquire_windows() -> Option<InstanceGuard> {
    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_RESTORE: i32 = 9;
    const SW_SHOW: i32 = 5;

    let name = to_wide("Local\\DisckoSingleInstanceMutex");
    unsafe {
        let handle = CreateMutexW(std::ptr::null_mut(), 1, name.as_ptr());
        if handle.is_null() {
            return Some(InstanceGuard { handle });
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            let title = to_wide("Discko");
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else {
                    ShowWindow(hwnd, SW_SHOW);
                }
                SetForegroundWindow(hwnd);
            }
            return None;
        }
        Some(InstanceGuard { handle })
    }
}

#[cfg(unix)]
fn acquire_unix(on_activate: impl Fn() + Send + Sync + 'static) -> Option<InstanceGuard> {
    use std::io::Write;
    use std::os::unix::net::{UnixListener, UnixStream};

    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    let uid = unsafe { libc::geteuid() };
    let sock_path = dir.join(format!("discko-{uid}.sock"));

    if let Ok(mut stream) = UnixStream::connect(&sock_path) {
        let _ = stream.write_all(b"show\n");
        let _ = stream.flush();
        return None;
    }

    let _ = std::fs::remove_file(&sock_path);
    if let Ok(listener) = UnixListener::bind(&sock_path) {
        let _ = std::thread::Builder::new()
            .name("discko-single".into())
            .spawn(move || {
                for conn in listener.incoming().flatten() {
                    drop(conn);
                    on_activate();
                }
            });
    }

    Some(InstanceGuard { sock_path })
}
