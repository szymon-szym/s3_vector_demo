use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
    pub struct Book {
        pub isbn13: u128,
        pub title: String,
        pub authors: String,
        pub categories: String,
        pub description: String,
    }

#[derive(Debug, Serialize)]
pub struct BookWithEmbeddings {
    pub item: Book,
    pub embeddings: Vec<f32>
}
