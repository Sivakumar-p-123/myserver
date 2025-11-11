use kv::kv_store_client::KvStoreClient;
use kv::{SetRequest, GetRequest, DeleteRequest};

pub mod kv {
    tonic::include_proto!("kv"); // same as in server
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = KvStoreClient::connect("http://[::1]:50051").await?;
    println!("✅ Connected to gRPC Key-Value Server");

    // 1️⃣ Set a key-value pair
    let request = tonic::Request::new(SetRequest {
        key: "name".to_string(),
        value: "Deepika Sri".to_string(),
    });
    let response = client.set(request).await?;
    println!("Set Response: {:?}", response.into_inner().message);

    // 2️⃣ Get the value
    let request = tonic::Request::new(GetRequest {
        key: "name".to_string(),
    });
    match client.get(request).await {
        Ok(res) => println!("Get Response: {:?}", res.into_inner().value),
        Err(err) => println!("Get Error: {}", err.message()),
    }

    // 3️⃣ Delete the key
    let request = tonic::Request::new(DeleteRequest {
        key: "name".to_string(),
    });
    match client.delete(request).await {
        Ok(res) => println!("Delete Response: {:?}", res.into_inner().message),
        Err(err) => println!("Delete Error: {}", err.message()),
    }

    // 4️⃣ Try to Get again (should fail)
    let request = tonic::Request::new(GetRequest {
        key: "name".to_string(),
    });
    match client.get(request).await {
        Ok(res) => println!("Unexpected Response: {:?}", res.into_inner().value),
        Err(err) => println!("Expected Error: {}", err.message()),
    }

    Ok(())
}
