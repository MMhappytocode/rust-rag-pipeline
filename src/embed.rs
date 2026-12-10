#[path = "readFilesExtractText.rs"]
mod read_file_extract_text;
#[path = "batchEmbedding.rs"]
mod batch_embedding;



pub async fn generate_embedding(folder: &str, _embedding_model: &str, _ollama_server: &str) {
    let documents = match read_file_extract_text::read_directory(std::path::Path::new(folder)) {
        Ok(documents) => documents,
        Err(error) => {
            eprintln!("Could not read folder {}: {}", folder, error);
            return;
        }
    };

    for (file_path, contents) in documents {
        println!("Read {} ({} bytes)", file_path, contents.len());
        // Pass `contents` and `embedding_model` to the embedding implementation.
        match generate_embedding_for_text(&contents, _embedding_model, _ollama_server).await {
            Ok(embedding) => println!("Generated embedding for {}: {:?}", file_path, embedding),
            Err(error) => eprintln!("Could not embed {}: {}", file_path, error),
        }
    }
}


async fn generate_embedding_for_text(
    text: &str,
    embedding_model: &str,
    ollama_server: &str,
) -> Result<Vec<Vec<f32>>, reqwest::Error> {
    // Placeholder implementation for generating embeddings.
    // Replace this with actual embedding generation logic using the specified model and server.
    let chunks = chunk_text(text, 1200, 200); // Example: chunk text into 1000-character chunks with 200-character overlap.
    println!(
        "Generating embedding for text ({} bytes) using model '{}' on server '{}'",
        text.len(),
        embedding_model,
        ollama_server
    );

    batch_embedding::get_batch_embeddings(
        &reqwest::Client::new(),
        ollama_server,
        embedding_model,
        &chunks,
    )
    .await
}

fn chunk_text(text: &str, max_chars: usize, overlap_chars: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut start = 0;

    while start < chars.len() {
        let mut end = (start + max_chars).min(chars.len());

        // Snap backward to a newline or space so we don't split a word in half
        if end < chars.len() {
            if let Some(pos) = chars[start..end]
                .iter()
                .rposition(|&c| c == '\n' || c == ' ')
            {
                if pos > max_chars / 2 {
                    end = start + pos;
                }
            }
        }

        let chunk: String = chars[start..end].iter().collect();
        if !chunk.trim().is_empty() {
            chunks.push(chunk.trim().to_string());
        }

        if end == chars.len() {
            break;
        }
        start = end.saturating_sub(overlap_chars);
    }

    chunks
}