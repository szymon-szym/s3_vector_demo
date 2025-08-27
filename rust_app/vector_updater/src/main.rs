use std::collections::HashMap;

use aws_sdk_s3vectors::types::{PutInputVector, VectorData};
use aws_smithy_types::Document;
use common::{embeddings_svc::{EmbeddingsService, TitanResponse}, models::{Book, BookWithEmbeddings}};
use futures::stream::{ self, StreamExt};

const MAX_CONCURENCY: usize = 5;
const S3_NAME: &str = "s3-vector-books";
const INDEX_NAME: &str = "books";


pub async fn get_book_with_embeddings(embeddings_svc: &EmbeddingsService, book: &Book) -> BookWithEmbeddings {

    let result: TitanResponse = embeddings_svc.get_embeddings(book.description.clone()).await;

    BookWithEmbeddings{
        item: book.clone(),
        embeddings: result.embedding,
    }

}

pub async fn upload_vectors(s3vectors_client: &aws_sdk_s3vectors::Client, book_with_embeddings: &BookWithEmbeddings) -> () {
    
    let mut metadata = HashMap::new();
    
    metadata.insert("source_text".to_string(), Document::String(book_with_embeddings.item.description.clone()));
    metadata.insert("categories".to_string(), Document::String(book_with_embeddings.item.categories.clone()));
    metadata.insert("title".to_string(), Document::String(book_with_embeddings.item.title.clone()));
    metadata.insert("authors".to_string(), Document::String(book_with_embeddings.item.authors.clone()));
    
    let vector_input =  
            PutInputVector::builder()
                .key(book_with_embeddings.item.isbn13.to_string())
                .data(VectorData::Float32(book_with_embeddings.embeddings.clone()))
                .metadata(Document::Object(metadata))
                .build()
                .unwrap();

    let _result = s3vectors_client
        .put_vectors()
        .vector_bucket_name(S3_NAME)
        .index_name(INDEX_NAME)
        .vectors(vector_input)
        .send()
        .await
        .unwrap();

    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;


}

#[tokio::main]
async fn main() {

    // Read books from CSV

    let mut reader = csv::Reader::from_path("books2.csv").unwrap();

    let books: Vec<Book> = reader.deserialize()
        .map(|res| res.unwrap())
        .collect();

    println!("extracted {} books", books.len());

    // Initialize AWS config
    
    let config = aws_config::from_env()
        .region("us-east-1")
        .load()
        .await;

    let embeddings_svc = EmbeddingsService::new(&config).await;
    
    let books_for_upload = books.iter()
        .filter(|b| !b.description.is_empty())
        .cloned()
        .collect::<Vec<_>>();

    println!("getting embeddings for {} books", books_for_upload.len());


    let embeddings = books_for_upload
        .iter()
        .map(|book| get_book_with_embeddings(&embeddings_svc, book))
        .collect::<Vec<_>>();

    let books_with_embeddings = stream::iter(embeddings)
        .buffer_unordered(MAX_CONCURENCY)
        .collect::<Vec<_>>()
        .await;
        
    println!("{:?}", books_with_embeddings.len());
    
    
    let s3_vectors_client = aws_sdk_s3vectors::Client::new(&config);

    let put_vectors_calls = books_with_embeddings
        .iter()
        .map(|be| upload_vectors(&s3_vectors_client, be))
        .collect::<Vec<_>>();

    println!("Uploading {} records to S3", put_vectors_calls.len());

    let _ = stream::iter(put_vectors_calls)
        .buffer_unordered(MAX_CONCURENCY)
        .collect::<Vec<_>>()
        .await;

}
