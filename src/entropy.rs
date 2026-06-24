use std::fs::File;
use std::io::Read;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

pub fn generate_v4() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    if read_urandom(&mut bytes).is_err() {
        fill_fallback(&mut bytes);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    bytes
}

fn read_urandom(bytes: &mut [u8; 16]) -> std::io::Result<()> {
    let mut file = File::open("/dev/urandom")?;
    file.read_exact(bytes)
}

fn fill_fallback(bytes: &mut [u8; 16]) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let pid = process::id() as u64;
    let stack = bytes.as_ptr() as usize as u64;
    let counter = COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let mut state = now ^ pid.rotate_left(32) ^ stack ^ counter;
    for chunk in bytes.chunks_mut(8) {
        state = splitmix64(state);
        let value = state.to_le_bytes();
        chunk.copy_from_slice(&value[..chunk.len()]);
    }
}

fn splitmix64(mut state: u64) -> u64 {
    state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
