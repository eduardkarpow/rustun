mod platform;

use std::fs::File;
use std::io::{Read, Write, Result};

pub struct TunDevice {
    file: File,
    name: String,
}

impl TunDevice {
    pub fn new(name: &str) -> Result<Self> {
        let (file, name) = platform::create_tun(name)?;
        Ok(Self { file, name })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn recv_packet(&mut self, buf: &mut [u8]) -> Result<usize> {
        let n = self.file.read(buf)?;
        if n == 0 {return Ok(0);}

        #[cfg(target_os = "macos")]
        {
            if n > 4 {
                buf.copy_within(4..n, 0);
                Ok(n - 4)
            } else {
                Ok(0)
            }
        }

        #[cfg(target_os = "linux")]
        {
            Ok(n);
        }
    }

    pub fn send_packet(&mut self, buf: &[u8]) -> Result<usize> {
        #[cfg(target_os = "macos")]
        {
            let mut mac_buf = vec![0u8; buf.len() + 4];
            mac_buf[3] = libc::AF_INET as u8;
            mac_buf[4..].copy_from_slice(buf);
            self.file.write(&mac_buf)?;
            Ok(buf.len())
        }
        #[cfg(target_os = "linux")]
        {
            self.file.write(buf)
        }
    }
}