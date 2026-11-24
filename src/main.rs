use scopeguard::defer;

use windows::Win32::Foundation;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Storage::FileSystem;
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_OVERLAPPED, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::core::PCWSTR;

use sysmon_common::CENTRAL_WIN32_NAME;

const CENTRAL_PATH: PCWSTR = PCWSTR::from_raw(CENTRAL_WIN32_NAME.as_ptr());

fn main() {
    let central = match unsafe {
        FileSystem::CreateFileW(
            CENTRAL_PATH,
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
    defer!(unsafe {
        let _ = Foundation::CloseHandle(central);
    });
}
