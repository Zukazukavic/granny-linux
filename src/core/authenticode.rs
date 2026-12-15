//! Verification of the game's `steam_api.dll`.
//!
//! SmartSteamEmu hooks the original Valve `steam_api.dll`; a modified (for
//! example "pre-cracked") DLL will not work.  The Windows launcher validates
//! the Authenticode signature, which cannot be done with Win32 APIs on Linux,
//! so the PE certificate table is inspected directly: the signer is looked up
//! in the embedded PKCS#7 blob.

use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

/// The result of the verification of a `steam_api.dll`.
#[derive(Clone, Debug, Default)]
pub struct SteamApiStatus {
    /// The path of the inspected file.
    pub path: String,
    /// Whether the file exists.
    pub exists: bool,
    /// Whether the file carries a Valve signature.
    pub signed: bool,
    /// The signers that were found in the certificate.
    pub signers: Vec<String>,
    /// The SHA-256 sum of the file.
    pub sha256: String,
    /// The size of the file in bytes.
    pub size: u64,
    /// A description of the problem, if there is one.
    pub error: Option<String>,
}

impl SteamApiStatus {
    /// A one line summary for the user interface.
    pub fn summary(&self) -> String {
        if !self.exists {
            return "steam_api.dll was not found".into();
        }
        if self.signed {
            return format!(
                "Signed by {}",
                self.signers.first().cloned().unwrap_or_default()
            );
        }
        match &self.error {
            Some(error) => error.clone(),
            None => "The file is not signed by Valve".into(),
        }
    }
}

/// The offset and the size of the PE certificate table.
#[derive(Clone, Copy, Debug)]
struct CertificateTable {
    offset: usize,
    size: usize,
}

/// Returns the file offset and the size of the PE certificate table.
fn find_certificate_table(buffer: &[u8]) -> Option<CertificateTable> {
    if buffer.len() < 0x40 {
        return None;
    }
    if u16::from_le_bytes([buffer[0], buffer[1]]) != 0x5a4d {
        return None; // 'MZ'
    }

    let pe_offset =
        u32::from_le_bytes([buffer[0x3c], buffer[0x3d], buffer[0x3e], buffer[0x3f]]) as usize;
    if pe_offset + 24 > buffer.len() {
        return None;
    }
    if u32::from_le_bytes([
        buffer[pe_offset],
        buffer[pe_offset + 1],
        buffer[pe_offset + 2],
        buffer[pe_offset + 3],
    ]) != 0x0000_4550
    {
        return None; // 'PE\0\0'
    }

    let optional_header_offset = pe_offset + 24;
    let magic = u16::from_le_bytes([
        buffer[optional_header_offset],
        buffer[optional_header_offset + 1],
    ]);
    let data_directory_offset = match magic {
        0x10b => optional_header_offset + 96,
        0x20b => optional_header_offset + 112,
        _ => return None,
    };

    let certificate_entry = data_directory_offset + 4 * 8;
    if certificate_entry + 8 > buffer.len() {
        return None;
    }

    let offset = u32::from_le_bytes([
        buffer[certificate_entry],
        buffer[certificate_entry + 1],
        buffer[certificate_entry + 2],
        buffer[certificate_entry + 3],
    ]) as usize;
    let size = u32::from_le_bytes([
        buffer[certificate_entry + 4],
        buffer[certificate_entry + 5],
        buffer[certificate_entry + 6],
        buffer[certificate_entry + 7],
    ]) as usize;
    if offset == 0 || size == 0 {
        return None;
    }
    Some(CertificateTable { offset, size })
}

/// Extracts the readable strings of the DER encoded PKCS#7 blob.
fn extract_der_strings(der: &[u8]) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    // UTF8String, PrintableString, IA5String, VisibleString and BMPString.
    let string_tags = [0x0c_u8, 0x13, 0x16, 0x1a, 0x1e];

    let mut index = 0usize;
    while index + 2 < der.len() {
        let tag = der[index];
        if !string_tags.contains(&tag) {
            index += 1;
            continue;
        }
        let length = der[index + 1];
        if length & 0x80 != 0 {
            index += 1;
            continue; // the long form is rare for the certificate names
        }
        if length == 0 || length > 0x80 {
            index += 1;
            continue;
        }
        let start = index + 2;
        let end = start + length as usize;
        if end > der.len() {
            index += 1;
            continue;
        }

        let slice = &der[start..end];
        let printable = slice.iter().all(|byte| (0x20..=0x7e).contains(byte));
        if printable {
            let value = String::from_utf8_lossy(slice).trim().to_string();
            if !value.is_empty() {
                strings.push(value);
            }
        }
        index = end;
    }

    strings
}

/// Checks whether the file carries a Valve signature.
pub fn verify_steam_api(file_path: &Path) -> SteamApiStatus {
    let mut status = SteamApiStatus {
        path: file_path.display().to_string(),
        ..Default::default()
    };

    let Ok(buffer) = fs::read(file_path) else {
        return status;
    };

    status.exists = true;
    status.size = buffer.len() as u64;

    let mut hasher = Sha256::new();
    hasher.update(&buffer);
    status.sha256 = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    let Some(table) = find_certificate_table(&buffer) else {
        status.error = Some("No Authenticode signature found".into());
        return status;
    };

    let end = table.offset.saturating_add(table.size).min(buffer.len());
    if table.offset >= buffer.len() {
        status.error = Some("Malformed certificate table".into());
        return status;
    }
    let certificate = &buffer[table.offset..end];
    if certificate.len() < 8 {
        status.error = Some("Malformed certificate table".into());
        return status;
    }

    // WIN_CERTIFICATE: dwLength(4) wRevision(2) wCertificateType(2) bCertificate(..)
    let certificate_type = u16::from_le_bytes([certificate[6], certificate[7]]);
    if certificate_type != 0x0002 {
        status.error = Some("Unsupported certificate type".into());
        return status;
    }

    let der = &certificate[8..];
    let signers = extract_der_strings(der);
    let mut unique: Vec<String> = Vec::new();
    for signer in signers {
        if signer.len() > 3 && !unique.contains(&signer) {
            unique.push(signer);
        }
    }
    status.signers = unique;
    status.signed = status
        .signers
        .iter()
        .any(|signer| signer.to_lowercase().contains("valve"));
    if !status.signed {
        status.error = Some(if status.signers.is_empty() {
            "No signer information found".to_string()
        } else {
            "The file is signed, but not by Valve".to_string()
        });
    }

    status
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a minimal PE file with an optional header and a certificate table.
    fn build_pe(certificate: Option<&[u8]>) -> Vec<u8> {
        let mut buffer = vec![0u8; 0x200];
        buffer[0] = b'M';
        buffer[1] = b'Z';
        let pe_offset = 0x80usize;
        buffer[0x3c..0x40].copy_from_slice(&(pe_offset as u32).to_le_bytes());
        buffer[pe_offset..pe_offset + 4].copy_from_slice(&[0x50, 0x45, 0x00, 0x00]);

        let optional_header_offset = pe_offset + 24;
        // PE32+
        buffer[optional_header_offset..optional_header_offset + 2]
            .copy_from_slice(&0x20bu16.to_le_bytes());
        let data_directory_offset = optional_header_offset + 112;
        let certificate_entry = data_directory_offset + 4 * 8;

        match certificate {
            Some(bytes) => {
                let offset = 0x200usize;
                buffer[certificate_entry..certificate_entry + 4]
                    .copy_from_slice(&(offset as u32).to_le_bytes());
                buffer[certificate_entry + 4..certificate_entry + 8]
                    .copy_from_slice(&(bytes.len() as u32).to_le_bytes());
                buffer.resize(offset + bytes.len(), 0);
                buffer[offset..].copy_from_slice(bytes);
            }
            None => {
                buffer[certificate_entry..certificate_entry + 4]
                    .copy_from_slice(&0u32.to_le_bytes());
                buffer[certificate_entry + 4..certificate_entry + 8]
                    .copy_from_slice(&0u32.to_le_bytes());
            }
        }
        buffer
    }

    /// Builds a PKCS#7 blob that contains a printable Valve subject.
    fn build_pkcs7(subject: &str) -> Vec<u8> {
        let mut blob = vec![0x30, 0x00, 0x06, 0x03];
        blob.extend_from_slice(&(subject.len() as u8).to_le_bytes()[..1]);
        blob.push(0x13); // PrintableString
        blob.push(subject.len() as u8);
        blob.extend_from_slice(subject.as_bytes());
        blob
    }

    fn write_temp(name: &str, content: &[u8]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn reports_a_missing_file() {
        let status = verify_steam_api(Path::new("/does/not/exist/steam_api.dll"));
        assert!(!status.exists);
        assert!(!status.signed);
        assert!(status.summary().contains("not found"));
    }

    #[test]
    fn detects_a_valve_signature() {
        let mut certificate = vec![0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00];
        certificate.extend_from_slice(&build_pkcs7("Valve Corporation"));
        let pe = build_pe(Some(&certificate));
        let path = write_temp("sse-steam-api-valve.dll", &pe);
        let status = verify_steam_api(&path);
        assert!(status.exists);
        assert!(status.signed, "the Valve signature was not detected");
        assert_eq!(
            status.signers.first().map(String::as_str),
            Some("Valve Corporation")
        );
        assert_eq!(status.sha256.len(), 64);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn detects_a_foreign_signature() {
        let mut certificate = vec![0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00];
        certificate.extend_from_slice(&build_pkcs7("Some Cracker Group"));
        let pe = build_pe(Some(&certificate));
        let path = write_temp("sse-steam-api-other.dll", &pe);
        let status = verify_steam_api(&path);
        assert!(status.exists);
        assert!(!status.signed);
        assert!(status.error.is_some());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn reports_a_missing_signature() {
        let pe = build_pe(None);
        let path = write_temp("sse-steam-api-unsigned.dll", &pe);
        let status = verify_steam_api(&path);
        assert!(status.exists);
        assert!(!status.signed);
        assert_eq!(
            status.error.as_deref(),
            Some("No Authenticode signature found")
        );
        let _ = fs::remove_file(path);
    }
}
