use aws_config::BehaviorVersion;
use common::{embeddings_svc::EmbeddingsService, s3Vector_svc::S3VectorsService};
use lambda_http::{run, service_fn, Error, IntoResponse, Request, RequestPayloadExt, Response};

use serde::Deserialize;

#[derive(Deserialize)]
struct Query {
    query: String,
    category: Option<String>
}

async fn function_handler(embeddings_svc: &EmbeddingsService, s3_vector_svc: &S3VectorsService, event: Request) -> Result<impl IntoResponse, Error> {

    let query = event.payload::<Query>()?.unwrap();

    let embeddings = embeddings_svc.get_embeddings(query.query.clone()).await;

    let books = s3_vector_svc.query_books(embeddings.embedding, query.category).await;


    let resp = Response::builder()
        .status(200)
        .header("content-type", "application/json")
        .body(serde_json::to_string(&books).unwrap())
        .map_err(Box::new)?;

    Ok(resp)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        // disable printing the name of the module in every log line.
        .with_target(false)
        // disabling time is handy because CloudWatch will add the ingestion time.
        .without_time()
        .init();

    let config = aws_config::defaults(BehaviorVersion::latest()).region("us-east-1").load().await;

    let embeddings_svc = EmbeddingsService::new(&config).await;

    let s3_vector_svc = S3VectorsService::new(&config).await;

    run(service_fn(|ev| {
        function_handler(&embeddings_svc, &s3_vector_svc, ev)
    })).await
}