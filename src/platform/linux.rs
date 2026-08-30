use libc::{ifreq, c_short, IFF_TUN, IFF_NO_PI};
use std::fs::{File, OpenOptions};
use std::io::Result;
use std::os::unix::io::AsRawFd;

const TUNSETIFF: u64 = 0x400454ca;

pub fn create_tun(name: &str) -> Result<(File, String)> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/net/tun")?;
    let mut ifr: ifreq = unsafe {std::mem::zeroed()};

    let bytes = name.as_bytes();
    let len = bytes.len().min(15);
    unsafe {
        std::ptr::copy_nonoverlapping(
            bytes.as_ptr() as *const libc::c_char,
            ifr.ifr_name.as_mut_ptr(),
            len
        );
        ifr.ifr_ifru.ifru_flags = (IFF_TUN | IFF_NO_PI) as c_short;
    }

    if unsafe {libc::ioctl(file.as_raw_fd(), TUNSETIFF as _, &mut ifr)} < 0 {
        return Err(std::io::Error::last_os_error());
    }

    Ok((file, name.to_string()))
}
