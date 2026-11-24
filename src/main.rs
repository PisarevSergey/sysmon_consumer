use windows::Win32::Foundation::{CloseHandle, GENERIC_READ};
use windows::Win32::Storage::FileSystem;
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_OVERLAPPED, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::core::w;

fn main() {
    let s = w!("test_string");

    let central = match unsafe {
        FileSystem::CreateFileW(
            s,
            GENERIC_READ.0,
            FILE_SHARE_DELETE | FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            None,
        )
    } {
        Ok(central) => central,
        Err(error) => {
            eprintln!("CreateFileW failed with error '{error}'");
            return;
        }
    };

    let _ = unsafe { CloseHandle(central) };
}
