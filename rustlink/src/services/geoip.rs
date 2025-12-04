use maxminddb::{geoip2, Reader};
use std::net::IpAddr;
use std::path::Path;
use std::sync::Arc;

pub struct GeoIpService {
    reader: Arc<Reader<Vec<u8>>>,
}

impl GeoIpService {
    pub fn new<P: AsRef<Path>>(db_path: P) -> Result<Self, String> {
        let reader = Reader::open_readfile(db_path)
            .map_err(|e| format!("Failed to open GeoIP database: {}", e))?;

        Ok(Self {
            reader: Arc::new(reader),
        })
    }

    pub fn get_country_code(&self, ip: &str) -> Option<String> {
        let ip_addr: IpAddr = ip.parse().ok()?;
        let lookup = self.reader.lookup(ip_addr).ok()?;
        let data: geoip2::Country = lookup.decode().ok()??;

        data.country.iso_code.map(|s| s.to_string())
    }

    pub fn get_country_name(&self, ip: &str) -> Option<String> {
        let ip_addr: IpAddr = ip.parse().ok()?;
        let lookup = self.reader.lookup(ip_addr).ok()?;
        let data: geoip2::Country = lookup.decode().ok()??;

        // names.english - это Option<&str>
        data.country.names.english.map(|s| s.to_string())
    }
}

pub fn extract_ip_from_headers(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
        })
        .or(Some("127.0.0.1".to_string()))  // ✅ Fallback для локальной разработки
}