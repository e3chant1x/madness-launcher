use std::ffi::{c_char, c_void, CString};

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[cfg(target_os = "linux")]
pub fn get_proc_address(name: &str) -> *const c_void {
    let Ok(cname) = CString::new(name) else { return std::ptr::null(); };
    unsafe {
        let lib = dlopen(b"libGL.so.1\0".as_ptr() as *const c_char, 1);
        if !lib.is_null() {
            let sym = dlsym(lib, cname.as_ptr());
            if !sym.is_null() { return sym; }
            let get_proc: Option<unsafe extern "C" fn(*const u8) -> *const c_void> =
                std::mem::transmute(dlsym(lib, b"glXGetProcAddressARB\0".as_ptr() as *const c_char));
            if let Some(f) = get_proc {
                return f(cname.as_ptr() as *const u8);
            }
        }
        std::ptr::null()
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *const c_void;
    fn wglGetProcAddress(name: *const u8) -> *const c_void;
}

#[cfg(target_os = "windows")]
pub fn get_proc_address(name: &str) -> *const c_void {
    let Ok(cname) = CString::new(name) else { return std::ptr::null(); };
    unsafe {
        let p = wglGetProcAddress(cname.as_ptr() as *const u8);
        if !p.is_null() { return p; }
        let lib = LoadLibraryA(b"opengl32.dll\0".as_ptr());
        if !lib.is_null() { return GetProcAddress(lib, cname.as_ptr() as *const u8); }
        std::ptr::null()
    }
}
