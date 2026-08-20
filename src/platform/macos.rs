use libc::{AF_INET, AF_SYSTEM, CTLIOCGINFO, PF_SYSTEM, SOCK_DGRAM, SYSPROTO_CONTROL, c_void, connect, ctl_info, getsockopt, ioctl, sockaddr_ctl, socket};
use std::ffi::CStr;
use std::fs::{File};
use std::io::{Read, Result};
use std::os::fd::{FromRawFd, RawFd};

const UTUN_OPT_IFNAME: i32 = 2;
const UTUN_CONTROL_NAME: &str = "com.apple.net.utun_control";

pub fn create_tun(_name: &str) -> Result<(File, String)> {
    unsafe {
        let fd: RawFd = socket(PF_SYSTEM, SOCK_DGRAM, SYSPROTO_CONTROL);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }

        let mut info: ctl_info = std::mem::zeroed();
        let name_bytes = UTUN_CONTROL_NAME.as_bytes();
        std::ptr::copy_nonoverlapping(
            name_bytes.as_ptr() as *const i8, 
            info.ctl_name.as_mut_ptr(),
            name_bytes.len(),
        );

        if ioctl(fd, CTLIOCGINFO, &mut info) < 0 {
            libc::close(fd);
            return Err(std::io::Error::last_os_error());
        }

        let mut addr: sockaddr_ctl = std::mem::zeroed();
        addr.sc_len = std::mem::size_of::<sockaddr_ctl>() as u8;
        addr.sc_family = AF_SYSTEM as u8;
        addr.ss_sysaddr = AF_SYSTEM as u16;
        addr.sc_id = info.ctl_id;
        addr.sc_unit = 0;

        let res = connect(
            fd,
            &addr as *const _ as *const libc::sockaddr,
            std::mem::size_of::<sockaddr_ctl>() as u32,
        );

        if res < 0 {
            libc::close(fd);
            return Err(std::io::Error::last_os_error());
        }

        let mut ifname = [0u8; 64];
        let mut ifname_len = ifname.len() as u32;
        if getsockopt(
            fd, 
            SYSPROTO_CONTROL, 
            UTUN_OPT_IFNAME, 
            ifname.as_mut_ptr() as *mut c_void,
            &mut ifname_len,
        ) < 0 {
            libc::close(fd);
            return Err(std::io::Error::last_os_error());
        }

        let name = CStr::from_ptr(ifname.as_ptr() as *const libc::c_char)
            .to_string_lossy()
            .into_owned();

        Ok((File::from_raw_fd(fd), name))
    }
}