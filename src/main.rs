mod embed;

#[tokio::main]
async fn main() {
    if let Err(error) = dotenvy::dotenv() {
        eprintln!("Could not load .env file: {}", error);
    }

    let ip_folder =
        std::env::var("IP_FOLDER").expect("IP_FOLDER environment variable not set in .env file");
    let em_model =
        std::env::var("Embedding_Model").expect("Embedding_Model environment variable not set in .env file");
    // let llm =
    //     std::env::var("Llm_Model").expect("Llm_Model environment variable not set in .env file");

    let ollama_server = std::env::var("Ollama_Server").expect("Ollama_Server environment variable not set in .env file");
    println!("IP Folder: {}", ip_folder);
    println!("Embedding Model: {}", em_model);
    // println!("LLM Model: {}", llm);
    println!("Ollama Server: {}", ollama_server);
    embed::generate_embedding(&ip_folder, &em_model, &ollama_server).await;
}
