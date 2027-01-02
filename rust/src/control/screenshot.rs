//! Screenshots through the engine's `Page.captureScreenshot`: viewport and
//! full-page (beyond-viewport clip), returned as decoded PNG bytes.

use base64::Engine;
use serde_json::{json, Value};

use crate::worker::error::WorkerError;
use crate::worker::page::Page;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screenshot {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub full_page: bool,
}

/// Read width/height from a PNG's IHDR chunk.
pub fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((width, height))
}

fn decode_png(result: &Value) -> Result<Vec<u8>, String> {
    let data = result
        .get("data")
        .and_then(Value::as_str)
        .ok_or_else(|| "captureScreenshot returned no data".to_string())?;
    base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|error| format!("invalid screenshot base64: {error}"))
}

/// Resize a full-page clip so neither side is degenerate.
pub fn clip_dimensions(width: f64, height: f64) -> (f64, f64) {
    (width.max(1.0).ceil(), height.max(1.0).ceil())
}

impl Page {
    async fn document_extent(&self) -> Result<(f64, f64), WorkerError> {
        let value = self
            .evaluate(
                "(() => { const doc = document.documentElement || document.body; \
                 return doc ? [Number(doc.scrollWidth || 0), Number(doc.scrollHeight || 0)] : [0, 0]; })()",
            )
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        let width = value.get(0).and_then(Value::as_f64).unwrap_or(0.0);
        let height = value.get(1).and_then(Value::as_f64).unwrap_or(0.0);
        Ok(clip_dimensions(width, height))
    }

    async fn capture(&self, params: Value, full_page: bool) -> Result<Screenshot, WorkerError> {
        let result = self
            .cdp
            .call_timeout(
                "Page.captureScreenshot",
                params,
                Some(&self.session),
                std::time::Duration::from_secs(15),
            )
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        let bytes = decode_png(&result).map_err(|_| WorkerError::Failure("Error".into()))?;
        let (width, height) =
            png_dimensions(&bytes).ok_or_else(|| WorkerError::Failure("Error".into()))?;
        Ok(Screenshot {
            bytes,
            width,
            height,
            full_page,
        })
    }

    /// Capture the current viewport as PNG.
    pub async fn screenshot_viewport(&self) -> Result<Screenshot, WorkerError> {
        self.capture(json!({"format": "png"}), false).await
    }

    /// Capture the whole scrollable document as PNG (`captureBeyondViewport`
    /// with a clip covering the document extent).
    pub async fn screenshot_full_page(&self) -> Result<Screenshot, WorkerError> {
        let (width, height) = self.document_extent().await?;
        self.capture(
            json!({
                "format": "png",
                "captureBeyondViewport": true,
                "clip": {"x": 0, "y": 0, "width": width, "height": height, "scale": 1},
            }),
            true,
        )
        .await
    }

    /// Capture an arbitrary clip rectangle as PNG.
    pub async fn screenshot_clip(
        &self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Result<Screenshot, WorkerError> {
        let (width, height) = clip_dimensions(width, height);
        self.capture(
            json!({
                "format": "png",
                "clip": {"x": x, "y": y, "width": width, "height": height, "scale": 1},
            }),
            false,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_header(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
        bytes
    }

    #[test]
    fn png_dimensions_reads_ihdr() {
        let bytes = png_header(1280, 720);
        assert_eq!(png_dimensions(&bytes), Some((1280, 720)));
    }

    #[test]
    fn png_dimensions_rejects_non_png() {
        assert_eq!(png_dimensions(b"not a png at all, really"), None);
        let mut broken = png_header(10, 10);
        broken[1] = b'X';
        assert_eq!(png_dimensions(&broken), None);
    }

    #[test]
    fn clip_dimensions_are_positive_ceilings() {
        assert_eq!(clip_dimensions(0.0, 0.0), (1.0, 1.0));
        assert_eq!(clip_dimensions(800.2, 2400.7), (801.0, 2401.0));
    }

    #[test]
    fn decode_png_accepts_base64_and_rejects_missing() {
        let encoded = base64::engine::general_purpose::STANDARD.encode(png_header(5, 6));
        assert_eq!(
            decode_png(&json!({"data": encoded})).unwrap(),
            png_header(5, 6)
        );
        assert!(decode_png(&json!({})).is_err());
    }
}
