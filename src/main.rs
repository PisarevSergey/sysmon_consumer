use std::ffi::c_void;
use std::mem;

use scopeguard::defer;

use windows::Win32::Foundation;
use windows::Win32::Foundation::{GENERIC_READ, HANDLE};
use windows::Win32::Storage::FileSystem;
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_OVERLAPPED, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO;

use windows::core::PCWSTR;

use sysmon_common::{CENTRAL_WIN32_NAME, CentralEvent, IOCTL_CENTRAL_GET_EVENT};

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

    print_events(central);
}

fn print_events(central: HANDLE) {
    loop {
        let mut event = CentralEvent::default();
        let mut bytes_returned = 0;
        let res = unsafe {
            IO::DeviceIoControl(
                central,
                IOCTL_CENTRAL_GET_EVENT,
                None,
                0,
                Some(&raw mut event as *mut c_void),
                mem::size_of_val(&event) as u32,
                Some(&raw mut bytes_returned),
                None,
            )
        };
        match res {
            Ok(_) => {
                report_event(event);
            }
            Err(err) => {
                eprintln!("DeviceIoControl failed with error '{err}'")
            }
        };
    }
}

fn report_event(event: CentralEvent) {
    match event {
        CentralEvent::ProcessEvent(proc_event) => {
            report_process_event(proc_event);
        }
        _ => {
            eprintln!("unexpected event type")
        }
    }
}

fn report_process_event(proc_event: sysmon_common::ProcessEvent) {
    match proc_event {
        sysmon_common::ProcessEvent::Start(proc_start) => {
            println!("{}: process start", proc_start.pid);
        }
        sysmon_common::ProcessEvent::Exit(proc_exit) => {
            println!("{}: process exit", proc_exit.pid)
        }
    }
}
