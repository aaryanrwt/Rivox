use anyhow::Result;

pub struct ReapiClient {
    pub endpoint: String,
}

impl ReapiClient {
    pub fn new(endpoint: String) -> Self {
        Self { endpoint }
    }

    pub async fn check_missing_blobs(&self, blob_digests: Vec<String>) -> Result<Vec<String>> {
        // Mock REAPI v2 protocol query
        tracing::info!(
            "Querying REAPI server at {} for missing blobs",
            self.endpoint
        );
        Ok(blob_digests)
    }

    pub async fn upload_blobs(&self, _blobs: Vec<(String, Vec<u8>)>) -> Result<()> {
        tracing::info!("Batch uploading blobs to REAPI server at {}", self.endpoint);
        Ok(())
    }
}
