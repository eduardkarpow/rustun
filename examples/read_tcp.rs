use rustun::TunDevice;
use std::io::Result;

fn main() -> Result<()> {
    let mut tun = TunDevice::new("tun0")?;
    println!("Scuccessfully initialized tun device: {}\n", tun.name());
    println!("please generate TCP traffic\n");

    let mut buf = [0u8; 2048];

    loop {
        let n = tun.recv_packet(&mut buf)?;
        if n < 20 {
            continue;
        }

        let packet = &buf[..n];
        let version = packet[0] >> 4;
        let protocol = packet[9];

        // IPV4 && TCP
        if version == 4 && protocol == 6 {
            let ihl = (packet[0] & 0x0F) as usize * 4;
            let src_ip = format!("{}.{}.{}.{}", packet[12], packet[13], packet[14], packet[15]);
            let dst_ip = format!("{}.{}.{}.{}", packet[16], packet[17], packet[18], packet[19]);

            let tcp = &packet[ihl..];
            let src_port = u16::from_be_bytes([tcp[0], tcp[1]]);
            let dst_port = u16::from_be_bytes([tcp[2], tcp[3]]);
            println!("[Test] TCP {src_ip}:{src_port} -> {dst_ip}:{dst_port} ({n} bytes)");
        }
    }
}