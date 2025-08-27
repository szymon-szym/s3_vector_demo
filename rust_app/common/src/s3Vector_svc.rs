use std::collections::HashMap;

use aws_sdk_s3vectors::types::VectorData;
use aws_smithy_types::Document;
use serde::Deserialize;
use serde_json::json;

use crate::models::Book;

const MAX_CONCURENCY: usize = 5;
const S3_NAME: &str = "s3-vector-books";
const INDEX_NAME: &str = "books";


pub struct S3VectorsService {
    client: aws_sdk_s3vectors::Client
}

impl S3VectorsService{

    pub async fn new(config: &aws_config::SdkConfig) -> Self {
        let client = aws_sdk_s3vectors::Client::new(config);
        S3VectorsService {
            client
        }
    }

    pub async fn query_books(&self, vector: Vec<f32>, category: Option<String>) -> Vec<Book> {

        let data = VectorData::Float32(vector);

        let category_filter = category
            .map(|category| {
                let mut category_json = HashMap::new();
                category_json.insert("categories".to_string(), Document::String(category));
                Document::Object(category_json)
            });

        let request = self.client
            .query_vectors()
            .vector_bucket_name(S3_NAME)
            .index_name(INDEX_NAME)
            .top_k(5)
            .query_vector(data)
            .set_filter(category_filter)
            .return_metadata(true);

        let result = request
            .send()
            .await
            .unwrap();
        
        let data = result
            .vectors()
            .iter()
            .map(|vector| {
                let id = vector.key().parse().unwrap();
                let metadata = vector.metadata().unwrap().as_object().unwrap();
                let source_text = metadata.get("source_text").unwrap().as_string().unwrap().to_string();;
                let title = metadata.get("title").unwrap().as_string().unwrap().to_string();
                let authors = metadata.get("authors").unwrap().as_string().unwrap().to_string();
                let categories = metadata.get("categories").unwrap().as_string().unwrap().to_string();

                Book { isbn13: id, title, authors, categories, description: source_text }
            })
            .collect::<Vec<_>>(); 

        println!("Result: {:?}", result);

        data
    }




}

