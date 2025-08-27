use aws_sdk_bedrockruntime::primitives::Blob;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize, Debug)]
pub struct TitanResponse {
    pub embedding: Vec<f32>
}

pub struct EmbeddingsService {
    client: aws_sdk_bedrockruntime::Client
}

impl EmbeddingsService{

    pub async fn new(config: &aws_config::SdkConfig) -> Self {
        let client = aws_sdk_bedrockruntime::Client::new(config);
        EmbeddingsService {
            client
        }
    }

    pub async fn get_embeddings(&self, query: String) -> TitanResponse {

        let body = json!({
            "inputText": query
        });
    
        let body_blob = Blob::new(serde_json::to_vec(&body).unwrap());
    
        let response = self.client
            .invoke_model()
            .model_id("amazon.titan-embed-text-v2:0")
            .body(body_blob)
            .send()
            .await
            .unwrap();
    
        let bytes = response.body().clone().into_inner();
        
        let result: TitanResponse = serde_json::from_slice(&bytes).unwrap();
    
        result
    
    }
}

