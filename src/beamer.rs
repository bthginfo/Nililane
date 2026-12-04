//! The projector stream. Switched on in the settings, the game serves its picture
//! in the local network: a laptop, television or projector with a browser opens the
//! address the settings show and sees the game as a stream of JPEG frames. Nothing
//! runs unless the player turns it on, and it is off again at the next start. Sound
//! stays on the device.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    thread,
    time::Duration,
};

use bevy::{
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
};

use crate::game::Game;

/// Ports tried in turn, so a second device or a leftover socket is no obstacle.
const PORTS: std::ops::Range<u16> = 8080..8090;
/// Seconds between two frames while somebody watches.
const FRAME_TIME: f32 = 1.0 / 12.0;
/// The stream is scaled down by whole factors until it is at most this wide.
const MAX_WIDTH: usize = 1280;
const MAX_VIEWERS: usize = 4;
const QUALITY: u8 = 72;

const PAGE: &str = r#"<!doctype html>
<html lang="de"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Nililane</title>
<style>
html,body{margin:0;height:100%;background:#0b2a2d;overflow:hidden}
img{width:100vw;height:100vh;object-fit:contain;display:block;cursor:pointer}
p{position:fixed;left:0;right:0;bottom:12px;margin:0;text-align:center;
font:16px system-ui,sans-serif;color:#f4e3b5;opacity:.75;transition:opacity 1s}
</style></head><body>
<img id="bild" src="/stream" alt="Nililane">
<p id="tipp">Klicken oder F11 für Vollbild</p>
<script>
const bild=document.getElementById('bild'),tipp=document.getElementById('tipp');
bild.onclick=()=>document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen();
setTimeout(()=>tipp.style.opacity=0,5000);
bild.onerror=()=>setTimeout(()=>bild.src='/stream?'+Date.now(),1500);
</script></body></html>"#;

/// What the settings show about the stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Off,
    /// Running; the address to open in a browser.
    On(String),
    /// No port could be opened.
    Failed,
}

static STATUS: Mutex<Status> = Mutex::new(Status::Off);

pub fn status() -> Status {
    STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn set_status(status: Status) {
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = status;
}

/// The newest encoded frame with its number; viewers wait on the signal.
#[derive(Default)]
struct Screen {
    frame: Mutex<(u64, Arc<Vec<u8>>)>,
    fresh: Condvar,
    viewers: AtomicUsize,
    stopped: AtomicBool,
}

struct Shot {
    width: usize,
    height: usize,
    bgra: bool,
    pixels: Vec<u8>,
}

struct Server {
    screen: Arc<Screen>,
    encoder: SyncSender<Shot>,
    port: u16,
}

#[derive(Resource, Default)]
pub struct Beamer {
    server: Option<Server>,
    since_frame: f32,
    /// A screenshot is on its way; the next one waits for it.
    pending: Arc<AtomicBool>,
}

/// The address of this device in the local network. No packet is sent: connecting
/// a UDP socket only asks the system which interface it would use.
fn local_address() -> Option<Ipv4Addr> {
    ["192.0.2.1:9", "10.255.255.255:9", "192.168.255.255:9"]
        .into_iter()
        .find_map(|probe| {
            let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
            socket.connect(probe).ok()?;
            match socket.local_addr().ok()?.ip() {
                std::net::IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => Some(ip),
                _ => None,
            }
        })
}

fn start() -> io::Result<Server> {
    let (listener, port) = PORTS
        .clone()
        .find_map(|port| {
            TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
                .ok()
                .map(|listener| (listener, port))
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::AddrInUse, "kein freier Port"))?;
    listener.set_nonblocking(true)?;
    let screen = Arc::new(Screen::default());
    let (encoder, shots) = sync_channel::<Shot>(1);

    let shared = screen.clone();
    thread::Builder::new()
        .name("nililane-beamer-bild".into())
        .spawn(move || {
            let mut rgb = Vec::new();
            while let Ok(shot) = shots.recv() {
                if let Some(jpeg) = encode(&shot, &mut rgb) {
                    let mut frame = shared.frame.lock().unwrap_or_else(|e| e.into_inner());
                    *frame = (frame.0 + 1, Arc::new(jpeg));
                    shared.fresh.notify_all();
                }
            }
        })?;

    let shared = screen.clone();
    thread::Builder::new()
        .name("nililane-beamer".into())
        .spawn(move || {
            while !shared.stopped.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let shared = shared.clone();
                        let _ = thread::Builder::new()
                            .name("nililane-beamer-gast".into())
                            .spawn(move || {
                                let _ = serve(stream, &shared);
                            });
                    }
                    Err(_) => thread::sleep(Duration::from_millis(120)),
                }
            }
        })?;
    Ok(Server {
        screen,
        encoder,
        port,
    })
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

fn serve(mut stream: TcpStream, screen: &Screen) -> io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(4)))?;
    stream.set_write_timeout(Some(Duration::from_secs(4)))?;
    stream.set_nodelay(true)?;
    let mut request = String::new();
    BufReader::new(stream.try_clone()?)
        .take(4096)
        .read_line(&mut request)?;
    let mut words = request.split_whitespace();
    let (Some("GET"), Some(target)) = (words.next(), words.next()) else {
        return respond(&mut stream, "405 Method Not Allowed", "text/plain", b"");
    };
    match target.split('?').next().unwrap_or_default() {
        "/" => respond(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            PAGE.as_bytes(),
        ),
        "/stream" => {
            if screen.viewers.fetch_add(1, Ordering::SeqCst) >= MAX_VIEWERS {
                screen.viewers.fetch_sub(1, Ordering::SeqCst);
                return respond(&mut stream, "503 Service Unavailable", "text/plain", b"");
            }
            let result = stream_frames(&mut stream, screen);
            screen.viewers.fetch_sub(1, Ordering::SeqCst);
            result
        }
        _ => respond(&mut stream, "404 Not Found", "text/plain", b""),
    }
}

fn stream_frames(stream: &mut TcpStream, screen: &Screen) -> io::Result<()> {
    stream.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary=bild\r\n\
          Cache-Control: no-store\r\nConnection: close\r\n\r\n",
    )?;
    let mut seen = 0;
    loop {
        let jpeg = {
            let mut frame = screen.frame.lock().unwrap_or_else(|e| e.into_inner());
            while frame.0 == seen {
                if screen.stopped.load(Ordering::Relaxed) {
                    return Ok(());
                }
                frame = screen
                    .fresh
                    .wait_timeout(frame, Duration::from_millis(500))
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
            seen = frame.0;
            frame.1.clone()
        };
        write!(
            stream,
            "--bild\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
            jpeg.len()
        )?;
        stream.write_all(&jpeg)?;
        stream.write_all(b"\r\n")?;
        stream.flush()?;
    }
}

/// Scales the shot down by a whole factor, averaging each block, and encodes it.
fn encode(shot: &Shot, rgb: &mut Vec<u8>) -> Option<Vec<u8>> {
    let step = shot.width.div_ceil(MAX_WIDTH).max(1);
    let (width, height) = (shot.width / step, shot.height / step);
    if width == 0 || height == 0 || shot.pixels.len() < shot.width * shot.height * 4 {
        return None;
    }
    let (red, blue) = if shot.bgra { (2, 0) } else { (0, 2) };
    rgb.clear();
    rgb.reserve(width * height * 3);
    let area = (step * step) as u32;
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0u32; 3];
            for row in 0..step {
                let start = ((y * step + row) * shot.width + x * step) * 4;
                for pixel in shot.pixels[start..start + step * 4].chunks_exact(4) {
                    sum[0] += u32::from(pixel[red]);
                    sum[1] += u32::from(pixel[1]);
                    sum[2] += u32::from(pixel[blue]);
                }
            }
            rgb.extend(sum.map(|channel| (channel / area) as u8));
        }
    }
    let mut jpeg = Vec::with_capacity(width * height / 6);
    jpeg_encoder::Encoder::new(&mut jpeg, QUALITY)
        .encode(
            rgb,
            u16::try_from(width).ok()?,
            u16::try_from(height).ok()?,
            jpeg_encoder::ColorType::Rgb,
        )
        .ok()?;
    Some(jpeg)
}

/// Starts and stops the server with the setting and takes a screenshot for the
/// viewers a few times a second. Without a viewer nothing is captured.
pub fn stream(
    mut commands: Commands,
    mut beamer: ResMut<Beamer>,
    mut game: ResMut<Game>,
    time: Res<Time<Real>>,
) {
    if game.beamer != beamer.server.is_some() {
        if game.beamer {
            match start() {
                Ok(server) => {
                    let host = local_address()
                        .map_or_else(|| "IP-Adresse-des-Geräts".to_string(), |ip| ip.to_string());
                    set_status(Status::On(format!("http://{host}:{}", server.port)));
                    beamer.server = Some(server);
                }
                Err(error) => {
                    warn!("Nililane Beamer: {error}");
                    set_status(Status::Failed);
                    game.beamer = false;
                }
            }
        } else if let Some(server) = beamer.server.take() {
            server.screen.stopped.store(true, Ordering::Relaxed);
            server.screen.fresh.notify_all();
            set_status(Status::Off);
        }
        game.dirty = true;
    }
    let Some(server) = &beamer.server else {
        return;
    };
    if server.screen.viewers.load(Ordering::Relaxed) == 0 {
        return;
    }
    let due = beamer.since_frame + time.delta_secs();
    // A screenshot that never arrives, say from a hidden window, is given up on.
    let waiting = beamer.pending.load(Ordering::Relaxed) && due < 2.0;
    if due < FRAME_TIME || waiting {
        beamer.since_frame = due;
        return;
    }
    let encoder = server.encoder.clone();
    let pending = beamer.pending.clone();
    pending.store(true, Ordering::Relaxed);
    beamer.since_frame = 0.0;
    commands.spawn(Screenshot::primary_window()).observe(
        move |capture: Trigger<ScreenshotCaptured>| {
            pending.store(false, Ordering::Relaxed);
            let image = &capture.event().0;
            let bgra = match image.texture_descriptor.format {
                TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => true,
                TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => false,
                _ => return,
            };
            let Some(pixels) = image.data.clone() else {
                return;
            };
            let shot = Shot {
                width: image.width() as usize,
                height: image.height() as usize,
                bgra,
                pixels,
            };
            // A busy encoder skips this frame instead of holding up the game.
            let _ = encoder.try_send(shot);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_is_scaled_to_the_stream_width_and_encoded() {
        let (width, height) = (2560, 1600);
        let shot = Shot {
            width,
            height,
            bgra: true,
            pixels: [10, 120, 240, 255].repeat(width * height),
        };
        let jpeg = encode(&shot, &mut Vec::new()).unwrap();
        assert_eq!(&jpeg[..2], [0xFF, 0xD8]);
        // The frame header (SOF0) carries the scaled size: 1280 × 800.
        let frame = jpeg.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        assert_eq!(&jpeg[frame + 5..frame + 9], [0x03, 0x20, 0x05, 0x00]);
    }

    #[test]
    fn a_browser_gets_the_page_and_the_frames() {
        let server = start().unwrap();
        let address = (Ipv4Addr::LOCALHOST, server.port);
        let fetch = |path: &str, bytes: usize| {
            let mut stream = TcpStream::connect(address).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            write!(stream, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut answer = vec![0; bytes];
            let mut read = 0;
            while read < bytes {
                match stream.read(&mut answer[read..]) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => read += n,
                }
            }
            String::from_utf8_lossy(&answer[..read]).into_owned()
        };
        assert!(fetch("/", 4096).contains("<img id=\"bild\" src=\"/stream\""));
        assert!(fetch("/geheim", 64).starts_with("HTTP/1.1 404"));

        let shot = Shot {
            width: 64,
            height: 40,
            bgra: false,
            pixels: vec![200; 64 * 40 * 4],
        };
        server.encoder.send(shot).unwrap();
        let answer = fetch("/stream", 220);
        assert!(answer.contains("multipart/x-mixed-replace"));
        assert!(answer.contains("Content-Type: image/jpeg"));
        server.screen.stopped.store(true, Ordering::Relaxed);
    }
}
