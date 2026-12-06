//! A finished recording, offered to whoever scans a QR code: a short link
//! that works without logging in, for one file, for a while
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rand::Rng;
use serde::Serialize;

use crate::output::overlay::Logo;

/// How long a link works
pub const VALID_FOR: Duration = Duration::from_secs(60 * 60);
/// How long the QR code stays on the HDMI screen
pub const SHOWN_FOR: Duration = Duration::from_secs(45);
const TOKEN_CHARS: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
const TOKEN_LEN: usize = 8;

struct Offer {
    dir: PathBuf,
    name: String,
    until: Instant,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct LastOffer {
    pub name: String,
    pub token: String,
    /// What the QR code says; empty when the box has no address yet
    pub url: String,
}

#[derive(Default)]
pub struct Downloads {
    offers: Mutex<HashMap<String, Offer>>,
    last: Mutex<Option<LastOffer>>,
}

impl Downloads {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// A new link for `name` in `dir`
    pub fn offer(&self, dir: PathBuf, name: String, web_port: u16) -> LastOffer {
        let token = new_token();
        let now = Instant::now();
        let mut offers = self.offers.lock().unwrap();
        offers.retain(|_, o| o.until > now);
        offers.insert(
            token.clone(),
            Offer {
                dir,
                name: name.clone(),
                until: now + VALID_FOR,
            },
        );
        let url = local_ipv4()
            .map(|ip| match web_port {
                80 => format!("http://{ip}/dl/{token}"),
                port => format!("http://{ip}:{port}/dl/{token}"),
            })
            .unwrap_or_default();
        let last = LastOffer { name, token, url };
        *self.last.lock().unwrap() = Some(last.clone());
        last
    }

    /// The file behind a link, while it works
    pub fn resolve(&self, token: &str) -> Option<(PathBuf, String)> {
        let offers = self.offers.lock().unwrap();
        let o = offers.get(token).filter(|o| o.until > Instant::now())?;
        Some((o.dir.clone(), o.name.clone()))
    }

    pub fn last(&self) -> Option<LastOffer> {
        self.last.lock().unwrap().clone()
    }
}

fn new_token() -> String {
    let mut rng = rand::rng();
    (0..TOKEN_LEN)
        .map(|_| TOKEN_CHARS[rng.random_range(0..TOKEN_CHARS.len())] as char)
        .collect()
}

/// The address phones reach the box at: WiFi first (its own hotspot,
/// usually), then Ethernet, then anything else that isn't loopback
pub fn local_ipv4() -> Option<String> {
    let mut found: Vec<(String, String)> = Vec::new();
    unsafe {
        let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut list) != 0 {
            return None;
        }
        let mut cur = list;
        while !cur.is_null() {
            let ifa = &*cur;
            if !ifa.ifa_addr.is_null() && (*ifa.ifa_addr).sa_family as i32 == libc::AF_INET {
                let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
                let ip = std::net::Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
                let name = std::ffi::CStr::from_ptr(ifa.ifa_name)
                    .to_string_lossy()
                    .into_owned();
                if !ip.is_loopback() {
                    found.push((name, ip.to_string()));
                }
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(list);
    }
    let rank = |name: &str| {
        if name.starts_with("wl") {
            0
        } else if name.starts_with("eth") || name.starts_with("en") {
            1
        } else if name.starts_with("usb") {
            2
        } else {
            3
        }
    };
    found.sort_by_key(|(name, _)| rank(name));
    found.into_iter().next().map(|(_, ip)| ip)
}

/// The QR code as a picture for the HDMI screen: black on white, with
/// a quiet zone, `module` pixels per square
pub fn qr_logo(data: &str, module: u32) -> Option<Logo> {
    const QUIET: u32 = 3;
    let code = qrcode::QrCode::with_error_correction_level(data, qrcode::EcLevel::M).ok()?;
    let n = code.width() as u32;
    let side = (n + 2 * QUIET) * module;
    let colors = code.to_colors();
    let mut bgra = vec![255u8; (side * side * 4) as usize];
    for (i, c) in colors.iter().enumerate() {
        if *c != qrcode::Color::Dark {
            continue;
        }
        let (cx, cy) = (i as u32 % n + QUIET, i as u32 / n + QUIET);
        for y in cy * module..(cy + 1) * module {
            for x in cx * module..(cx + 1) * module {
                let at = ((y * side + x) * 4) as usize;
                bgra[at..at + 3].copy_from_slice(&[0, 0, 0]);
            }
        }
    }
    Some(Logo {
        width: side,
        height: side,
        bgra,
    })
}

/// The QR code as SVG, for the web page
pub fn qr_svg(data: &str) -> Option<String> {
    use std::fmt::Write;
    const QUIET: usize = 3;
    let code = qrcode::QrCode::with_error_correction_level(data, qrcode::EcLevel::M).ok()?;
    let n = code.width();
    let side = n + 2 * QUIET;
    let mut path = String::new();
    for (i, c) in code.to_colors().iter().enumerate() {
        if *c == qrcode::Color::Dark {
            let _ = write!(path, "M{} {}h1v1h-1z", i % n + QUIET, i / n + QUIET);
        }
    }
    Some(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" shape-rendering="crispEdges"><rect width="{side}" height="{side}" fill="#fff"/><path d="{path}" fill="#000"/></svg>"##
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_resolve_until_they_expire() {
        let d = Downloads::new();
        let offer = d.offer("/tmp".into(), "a.mp4".into(), 80);
        assert_eq!(offer.token.len(), TOKEN_LEN);
        assert_eq!(
            d.resolve(&offer.token),
            Some((PathBuf::from("/tmp"), "a.mp4".into()))
        );
        assert_eq!(d.resolve("nope"), None);
        d.offers
            .lock()
            .unwrap()
            .get_mut(&offer.token)
            .unwrap()
            .until = Instant::now();
        assert_eq!(d.resolve(&offer.token), None);
    }

    #[test]
    fn qr_pictures() {
        let logo = qr_logo("http://192.168.4.1/dl/abcdefgh", 4).unwrap();
        assert_eq!(logo.bgra.len(), (logo.width * logo.height * 4) as usize);
        // The corner is quiet zone: white
        assert_eq!(&logo.bgra[..4], &[255, 255, 255, 255]);
        assert!(qr_svg("x").unwrap().starts_with("<svg"));
    }
}
