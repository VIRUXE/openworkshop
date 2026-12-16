//! Pure-Rust random-access reader for encrypted and plaintext `.IDF` containers.
//!
//! Supports all container layers directly from an AutoData installation directory:
//! 1. Outer 20-byte `*safenet` envelope with random-access AES-128-ECB mask XOR
//!    (12 wrapped files such as `MIDLINKS.IDF`, `TDNOTES.IDF`, `SGNOTES.IDF`, `WAGRAPH.IDF`).
//! 2. Per-directory-entry and per-record-body Blowfish CBC with partial-block CFB tail
//!    (independent chain reset per unit, initial IV = `E(0)`).
//! 3. Plaintext `ID` containers (e.g. `WDEP.DAT` or already-decoded `.IDF` copies).
//! 4. LSB-first variable-width (9..12 bit) LZW decompression for `LZ` bodies and direct
//!    passthrough for `NC` bodies.

use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes128;
use blowfish::Blowfish;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

const AES_KEY_16: [u8; 16] = [
    0x71, 0xe3, 0x43, 0xda, 0xa1, 0x61, 0xc0, 0x09, 0x90, 0xfa, 0x09, 0x12, 0xdb, 0x31, 0x0d, 0xf2,
];

/// Built-in 20-byte SHA-1 Blowfish keys for supported AutoData releases.
const BF_KEY_CDA344: [u8; 20] = [
    0xd0, 0xcf, 0xc4, 0xe5, 0x87, 0xc6, 0x24, 0x70, 0x4f, 0xe7, 0xeb, 0x1e, 0xb5, 0x85, 0x8b, 0xf7,
    0x68, 0xeb, 0x14, 0x4b,
];

/// Captured 2026-12-16 from a running AutoData 3.41 PT-PT (CDA3.38 / 8.500)
/// process: the 20-byte Blowfish key the app hands its decryptor (global at
/// 0x89c5c4). Verified against 79/79 ID containers in that release.
const BF_KEY_CDA338: [u8; 20] = [
    0xc5, 0x7e, 0x8b, 0x1d, 0xdd, 0xd3, 0x1c, 0x34, 0x2e, 0x5e, 0xad, 0x27, 0xd5, 0x2e, 0xc4, 0xdc,
    0x37, 0xf5, 0x8f, 0x51,
];

const BUILTIN_BF_KEYS: &[(&str, [u8; 20])] = &[
    ("AutoData 3.45 (CDA3.44)", BF_KEY_CDA344),
    ("AutoData 3.41 PT-PT (CDA3.38)", BF_KEY_CDA338),
];

const EXPECTED_BF_IV_CDA344: [u8; 8] = [0xe4, 0x13, 0x4c, 0x45, 0x49, 0x8c, 0x3e, 0x15];
const SAFENET_SIG: &[u8; 12] = b"*safenet\x01\x00\x00\x14";
const RAINBOW_SIG: &[u8; 12] = b"*Rainbow\x14\x00\x00\x00";

const WDGRAPH_32810_OFFSET: u64 = 206_746_019;
const WDGRAPH_32810_LENGTH: u32 = 34_556;
const WDGRAPH_32810_SHA256: [u8; 32] = [
    0x12, 0x29, 0x75, 0xbd, 0x72, 0xbd, 0x5d, 0xd7, 0x6a, 0xfa, 0xb8, 0x13, 0x91, 0x3f, 0xdd, 0x43,
    0xab, 0x86, 0x88, 0xe5, 0xda, 0xa3, 0x1e, 0x7d, 0xcd, 0x58, 0xae, 0x0f, 0xfa, 0x19, 0xef, 0x57,
];

struct BfCtx {
    bf: Blowfish,
    iv: [u8; 8],
}

fn aes_ctx() -> &'static Aes128 {
    static AES: OnceLock<Aes128> = OnceLock::new();
    AES.get_or_init(|| Aes128::new_from_slice(&AES_KEY_16).expect("valid 16-byte AES key"))
}

fn bf_ctx_for(key: [u8; 20]) -> Arc<BfCtx> {
    static CACHE: OnceLock<Mutex<HashMap<[u8; 20], Arc<BfCtx>>>> = OnceLock::new();
    let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().unwrap();
    if let Some(existing) = guard.get(&key) {
        return existing.clone();
    }
    let bf = Blowfish::new_from_slice(&key).expect("valid 20-byte Blowfish key");
    let mut iv = [0u8; 8];
    bf.encrypt_block((&mut iv).into());
    if key == BF_KEY_CDA344 {
        assert_eq!(iv, EXPECTED_BF_IV_CDA344, "Blowfish E(0) initial IV mismatch");
    }
    let ctx = Arc::new(BfCtx { bf, iv });
    guard.insert(key, ctx.clone());
    ctx
}

/// Pure-Rust FIPS 180-4 SHA-1 used to hash custom user-supplied archive passphrases
/// exactly as `TIDFEncryption` (`TDCP_sha1`) does.
pub fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 80];
    for chunk in msg.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

/// Parse a user-supplied archive key string: either a 40-char hex SHA-1 digest
/// (optionally prefixed with `hex:`) or a raw passphrase hashed with SHA-1.
pub fn parse_archive_key(spec: &str) -> Option<[u8; 20]> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return None;
    }
    let hex_cand = trimmed.strip_prefix("hex:").unwrap_or(trimmed).trim();
    if hex_cand.len() == 40 && hex_cand.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut out = [0u8; 20];
        for i in 0..20 {
            out[i] = u8::from_str_radix(&hex_cand[i * 2..i * 2 + 2], 16).ok()?;
        }
        return Some(out);
    }
    Some(sha1_digest(trimmed.as_bytes()))
}

/// Assemble the ordered Blowfish key ring to probe against `.IDF` headers:
/// explicit custom key -> `AUTODATA_KEY` env var -> built-in release keys.
pub fn build_key_ring(custom_key: Option<&str>) -> Vec<[u8; 20]> {
    let mut keys = Vec::new();
    if let Some(spec) = custom_key {
        if let Some(k) = parse_archive_key(spec) {
            keys.push(k);
        }
    }
    if let Ok(env_k) = std::env::var("AUTODATA_KEY") {
        if let Some(k) = parse_archive_key(&env_k) {
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
    }
    for &(_, k) in BUILTIN_BF_KEYS {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    keys
}

/// Decode the 20-byte outer file probe signature (port of 0x149B4F0 / 0x149B58B).
fn outer_signature(head: &[u8; 20]) -> [u8; 12] {
    let a = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let b = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);

    let mut d = (a.rotate_left(1) ^ 0x94B3_2A7F)
        .rotate_left(1)
        .wrapping_add(b)
        .rotate_left(1)
        .wrapping_sub(0x5EC6_8D01);

    let mut sig = [0u8; 12];
    for (idx, &value) in head[8..20].iter().enumerate() {
        let n = (12 - idx) as u8;
        let mut x = value.wrapping_sub(n).rotate_right(1);
        x = (x ^ ((d >> 24) as u8)).rotate_right(1);
        x = x.wrapping_add((d >> 16) as u8).rotate_right(1);
        x = (x ^ ((d >> 8) as u8)).rotate_right(1);
        sig[idx] = x.wrapping_sub(d as u8).rotate_right(1).wrapping_add(n);
        d = d
            .rotate_left(1)
            .wrapping_add(a)
            .rotate_left(1)
            .wrapping_sub(b)
            .rotate_left(1);
    }
    sig
}

/// Apply the `*safenet` random-access AES-128-ECB XOR mask in place at physical file offset.
fn special_xor_in_place(buf: &mut [u8], phys_offset: u64, head12: &[u8; 12]) {
    if buf.is_empty() {
        return;
    }
    let aes = aes_ctx();
    let mut cur_epoch: Option<u32> = None;
    let mut mask = [0u8; 16];

    for (i, byte) in buf.iter_mut().enumerate() {
        let phys_pos = phys_offset + i as u64;
        let epoch = 0x2710u32.wrapping_add((phys_pos >> 7) as u32);
        if cur_epoch != Some(epoch) {
            let mut blk = [0u8; 16];
            blk[..12].copy_from_slice(head12);
            blk[12..16].copy_from_slice(&epoch.to_le_bytes());
            aes.encrypt_block((&mut blk).into());
            mask = blk;
            cur_epoch = Some(epoch);
        }
        let pos_in_epoch = (phys_pos & 127) as usize;
        *byte ^= mask[pos_in_epoch & 15] ^ (pos_in_epoch as u8);
    }
}

/// Decrypt one independent DCPcrypt Blowfish CBC buffer in place (including 1..7 byte CFB tail).
fn bf_decrypt_in_place(buf: &mut [u8], key: [u8; 20]) {
    let ctx = bf_ctx_for(key);
    let bf = &ctx.bf;
    let mut chain = ctx.iv;

    let full_end = buf.len() & !7;
    for chunk in buf[..full_end].chunks_exact_mut(8) {
        let mut ct = [0u8; 8];
        ct.copy_from_slice(chunk);
        let mut pt = ct;
        bf.decrypt_block((&mut pt).into());
        for j in 0..8 {
            chunk[j] = pt[j] ^ chain[j];
        }
        chain = ct;
    }

    if full_end < buf.len() {
        let mut ks = chain;
        bf.encrypt_block((&mut ks).into());
        for (j, b) in buf[full_end..].iter_mut().enumerate() {
            *b ^= ks[j];
        }
    }
}

/// Pure-Rust zero-overhead LSB-first variable-width (9..12 bit) LZW decompressor.
/// Port of `TIDFCompression.UncompressRawData` (0x58624C).
pub fn decompress_lz(payload: &[u8], expected: usize) -> Result<Vec<u8>, String> {
    const CLEAR: usize = 256;
    const EOF: usize = 257;
    const NONE: u16 = u16::MAX;

    let mut prefix = [NONE; 4096];
    let mut suffix = [0u8; 4096];
    let mut first_byte = [0u8; 4096];
    for i in 0..256 {
        suffix[i] = i as u8;
        first_byte[i] = i as u8;
    }
    let mut stack = [0u8; 4096];

    let mut next_code: usize = 258;
    let mut width: u32 = 9;
    let mut prev_code: u16 = NONE;
    let mut out = Vec::with_capacity(expected);
    let mut acc: u64 = 0;
    let mut remaining: u32 = 0;

    for &byte in payload {
        acc |= (byte as u64) << remaining;
        remaining += 8;
        if remaining < width {
            continue;
        }
        let code = (acc & ((1u64 << width) - 1)) as usize;
        acc >>= width;
        remaining -= width;

        if code == EOF {
            if out.len() != expected {
                return Err(format!(
                    "LZ produced {} bytes, expected {expected}",
                    out.len()
                ));
            }
            return Ok(out);
        }
        if code == CLEAR {
            next_code = 258;
            width = 9;
            prev_code = NONE;
            continue;
        }

        let cur_first: u8;
        let mut sp = 0usize;

        if code < next_code {
            cur_first = first_byte[code];
            let mut c = code;
            while c >= 256 {
                if sp >= 4096 {
                    return Err("LZ phrase stack overflow".to_string());
                }
                stack[sp] = suffix[c];
                sp += 1;
                c = prefix[c] as usize;
            }
            stack[sp] = c as u8;
            sp += 1;
        } else if code == next_code && prev_code != NONE {
            let p = prev_code as usize;
            cur_first = first_byte[p];
            stack[sp] = cur_first;
            sp += 1;
            let mut c = p;
            while c >= 256 {
                if sp >= 4096 {
                    return Err("LZ phrase stack overflow".to_string());
                }
                stack[sp] = suffix[c];
                sp += 1;
                c = prefix[c] as usize;
            }
            stack[sp] = c as u8;
            sp += 1;
        } else {
            return Err(format!("LZ invalid code {code}, next_free {next_code}"));
        }

        if out.len() + sp > expected {
            return Err(format!("LZ exceeds declared length {expected}"));
        }
        while sp > 0 {
            sp -= 1;
            out.push(stack[sp]);
        }

        if prev_code != NONE && next_code < 4096 {
            prefix[next_code] = prev_code;
            suffix[next_code] = cur_first;
            first_byte[next_code] = first_byte[prev_code as usize];
            next_code += 1;
            if matches!(next_code, 512 | 1024 | 2048) {
                width += 1;
            }
        }
        prev_code = code as u16;
    }

    Err("LZ stream ended without EOF code".to_string())
}

#[derive(Debug, Clone, Copy)]
pub struct ChunkLoc {
    pub offset: u64,
    pub length: u32,
}

#[derive(Debug, Clone, Copy)]
enum OuterMode {
    Passthrough,
    Special { head12: [u8; 12] },
}

/// Random-access reader for one `.IDF` container file (encrypted or plaintext).
#[derive(Debug)]
pub struct IdfArchive {
    pub path: PathBuf,
    outer: OuterMode,
    bf_key: Option<[u8; 20]>,
    logical_size: u64,
    pub keys: Vec<String>,
    pub index: HashMap<String, ChunkLoc>,
    upper_map: HashMap<String, String>,
}

impl IdfArchive {
    #[allow(dead_code)]
    pub fn open(path: &Path) -> Result<Self, String> {
        let ring = build_key_ring(None);
        Self::open_with_keys(path, &ring)
    }

    pub fn open_with_keys(path: &Path, key_ring: &[[u8; 20]]) -> Result<Self, String> {
        let mut fh = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
        let file_len = fh
            .metadata()
            .map_err(|e| format!("stat {}: {e}", path.display()))?
            .len();
        if file_len < 10 {
            return Err(format!("{}: file too short ({file_len} B)", path.display()));
        }

        let (outer, logical_size) = if file_len >= 20 {
            let mut head20 = [0u8; 20];
            fh.read_exact(&mut head20)
                .map_err(|e| format!("read probe {}: {e}", path.display()))?;
            let sig = outer_signature(&head20);
            if &sig == SAFENET_SIG {
                let mut head12 = [0u8; 12];
                head12.copy_from_slice(&head20[..12]);
                (OuterMode::Special { head12 }, file_len - 20)
            } else if &sig == RAINBOW_SIG {
                return Err(format!(
                    "{}: unsupported Rainbow wrapper",
                    path.display()
                ));
            } else {
                (OuterMode::Passthrough, file_len)
            }
        } else {
            (OuterMode::Passthrough, file_len)
        };

        // Read first 10 logical bytes and detect plaintext vs Blowfish-CBC encrypted ID header.
        let mut raw_head10 = [0u8; 10];
        read_logical_exact(&mut fh, outer, 0, &mut raw_head10)
            .map_err(|e| format!("read header {}: {e}", path.display()))?;

        let (bf_key, head10) = if &raw_head10[0..2] == b"ID" {
            (None, raw_head10)
        } else {
            let mut matched: Option<([u8; 20], [u8; 10])> = None;
            let mut last_hdr = [0u8; 2];
            for &candidate in key_ring {
                let mut probe = raw_head10;
                bf_decrypt_in_place(&mut probe, candidate);
                last_hdr = [probe[0], probe[1]];
                if &probe[0..2] == b"ID" {
                    let w = u32::from_le_bytes([probe[2], probe[3], probe[4], probe[5]]) as usize;
                    let c = u32::from_le_bytes([probe[6], probe[7], probe[8], probe[9]]) as u64;
                    let stride = (w as u64).saturating_add(8);
                    let needed = stride.saturating_add(c.saturating_mul(stride));
                    if (2..=255).contains(&w) && needed <= logical_size {
                        matched = Some((candidate, probe));
                        break;
                    }
                }
            }
            match matched {
                Some((k, h)) => (Some(k), h),
                None => {
                    return Err(format!(
                        "{}: could not decrypt ID container header (got {:02x} {:02x})",
                        path.display(),
                        last_hdr[0],
                        last_hdr[1]
                    ));
                }
            }
        };

        let width = u32::from_le_bytes([head10[2], head10[3], head10[4], head10[5]]) as usize;
        let count = u32::from_le_bytes([head10[6], head10[7], head10[8], head10[9]]) as usize;
        if !(2..=255).contains(&width) {
            return Err(format!("{}: invalid key width {width}", path.display()));
        }
        let stride = width + 8;
        let dir_bytes = (count as u64)
            .checked_mul(stride as u64)
            .ok_or_else(|| "directory overflow".to_string())?;
        let first_body = (stride as u64)
            .checked_add(dir_bytes)
            .ok_or_else(|| "directory overflow".to_string())?;
        if first_body > logical_size {
            return Err(format!(
                "{}: directory ({first_body}) exceeds logical size ({logical_size})",
                path.display()
            ));
        }

        let mut keys = Vec::with_capacity(count);
        let mut index = HashMap::with_capacity(count);
        let mut upper_map = HashMap::with_capacity(count);

        if count > 0 {
            let mut table = vec![0u8; dir_bytes as usize];
            read_logical_exact(&mut fh, outer, stride as u64, &mut table)
                .map_err(|e| format!("read directory {}: {e}", path.display()))?;

            for entry in table.chunks_exact_mut(stride) {
                if let Some(k) = bf_key {
                    bf_decrypt_in_place(entry, k);
                }
                let key_len = (entry[0] as usize).min(width.saturating_sub(1));
                let key: String = entry[1..1 + key_len].iter().map(|&b| b as char).collect();
                let off = u32::from_le_bytes([
                    entry[width],
                    entry[width + 1],
                    entry[width + 2],
                    entry[width + 3],
                ]) as u64;
                let len = u32::from_le_bytes([
                    entry[width + 4],
                    entry[width + 5],
                    entry[width + 6],
                    entry[width + 7],
                ]);
                let upper = key.to_uppercase();
                keys.push(key.clone());
                upper_map.entry(upper).or_insert_with(|| key.clone());
                index.insert(key, ChunkLoc { offset: off, length: len });
            }
        }

        Ok(Self {
            path: path.to_path_buf(),
            outer,
            bf_key,
            logical_size,
            keys,
            index,
            upper_map,
        })
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.index.contains_key(key) || self.upper_map.contains_key(&key.to_uppercase())
    }

    pub fn resolve_key<'a>(&'a self, key: &'a str) -> Option<&'a str> {
        if self.index.contains_key(key) {
            Some(key)
        } else {
            self.upper_map.get(&key.to_uppercase()).map(String::as_str)
        }
    }

    /// Read, decrypt, and LZW-decompress one chunk by exact or case-insensitive key.
    pub fn read_chunk(&self, key: &str) -> Option<Vec<u8>> {
        let actual_key = self.resolve_key(key)?;
        let loc = *self.index.get(actual_key)?;
        let mut fh = File::open(&self.path).ok()?;
        self.read_loc_with_file(&mut fh, actual_key, loc).ok()
    }

    /// Read one chunk by exact `ChunkLoc` (for pre-indexed lookup tables such as graphics).
    pub fn read_loc(&self, key: &str, loc: ChunkLoc) -> Option<Vec<u8>> {
        let mut fh = File::open(&self.path).ok()?;
        self.read_loc_with_file(&mut fh, key, loc).ok()
    }

    /// Stream every chunk sequentially using one open file handle (fast batch scans).
    pub fn for_each_chunk(&self, mut f: impl FnMut(&str, Vec<u8>)) -> Result<(), String> {
        let mut fh = File::open(&self.path).map_err(|e| format!("open {}: {e}", self.path.display()))?;
        for key in &self.keys {
            if let Some(&loc) = self.index.get(key) {
                if let Ok(payload) = self.read_loc_with_file(&mut fh, key, loc) {
                    f(key, payload);
                }
            }
        }
        Ok(())
    }

    fn read_loc_with_file(
        &self,
        fh: &mut File,
        key: &str,
        loc: ChunkLoc,
    ) -> Result<Vec<u8>, String> {
        if loc.length < 10 || loc.offset + (loc.length as u64) > self.logical_size {
            return Err(format!("chunk {key} out of bounds"));
        }
        let mut buf = vec![0u8; loc.length as usize];
        read_logical_exact(fh, self.outer, loc.offset, &mut buf)?;

        // Hash-checked one-bit in-memory repair for known damaged sector in WDGRAPH.IDF key 32810.
        if self.bf_key == Some(BF_KEY_CDA344)
            && key == "32810"
            && loc.offset == WDGRAPH_32810_OFFSET
            && loc.length == WDGRAPH_32810_LENGTH
        {
            let digest = Sha256::digest(&buf);
            if digest.as_slice() == WDGRAPH_32810_SHA256 {
                buf[14273] ^= 1;
            }
        }

        if let Some(k) = self.bf_key {
            bf_decrypt_in_place(&mut buf, k);
        }

        let tag = &buf[0..2];
        let raw_len = u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]) as usize;
        let stored_len = u32::from_le_bytes([buf[6], buf[7], buf[8], buf[9]]) as usize;
        if stored_len + 10 != buf.len() {
            return Err(format!(
                "chunk {key}: stored_len {stored_len} + 10 != {}",
                buf.len()
            ));
        }

        match tag {
            b"NC" => Ok(buf[10..].to_vec()),
            b"LZ" => decompress_lz(&buf[10..], raw_len),
            _ => Err(format!("chunk {key}: invalid body tag {tag:?}")),
        }
    }
}

fn read_logical_exact(
    fh: &mut File,
    outer: OuterMode,
    logical_off: u64,
    buf: &mut [u8],
) -> Result<(), String> {
    let phys_off = match outer {
        OuterMode::Passthrough => logical_off,
        OuterMode::Special { .. } => logical_off + 20,
    };
    fh.seek(SeekFrom::Start(phys_off))
        .map_err(|e| format!("seek @{phys_off}: {e}"))?;
    fh.read_exact(buf)
        .map_err(|e| format!("read {}B @{phys_off}: {e}", buf.len()))?;
    if let OuterMode::Special { ref head12 } = outer {
        special_xor_in_place(buf, phys_off, head12);
    }
    Ok(())
}

/// Decode bytes as Windows-1252 (standard encoding across `.IDF` XML/HTML records).
pub fn decode_cp1252(raw: &[u8]) -> String {
    let (cow, _, _) = encoding_rs::WINDOWS_1252.decode(raw);
    cow.into_owned()
}
