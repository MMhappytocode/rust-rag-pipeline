
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct BatchEmbedReq<'a> {
    model: &'a str,
    input: &'a [String],
}

#[derive(Deserialize)]
struct BatchEmbedResp {
    embeddings: Vec<Vec<f32>>,
}

pub async fn get_batch_embeddings(
    http: &reqwest::Client,
    base_url: &str,
    model: &str,
    chunks: &[String],
) -> Result<Vec<Vec<f32>>, reqwest::Error> {
    let mut all_embeddings = Vec::with_capacity(chunks.len());

    // Process 16 chunks per HTTP call to keep memory and payload sizes predictable
    for batch in chunks.chunks(16) {
        let res: BatchEmbedResp = http
            .post(format!("{}/api/embed", base_url))
            .json(&BatchEmbedReq {
                model,
                input: batch,
            })
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        all_embeddings.extend(res.embeddings);
    }

    Ok(all_embeddings)
}