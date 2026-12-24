use laravel::{prelude::*, validation::Validate};
use serde::{Serialize, Deserialize};

#[derive(Serialize)]
struct Product {
    id: u64,
    name: String,
    price: u32
}

#[derive(Deserialize, Validate)]
struct NewProduct {
    name: String,
    price: u32
}

pub fn routes(route: &mut Router) {
    route.get("/hello", async || "hello working");
    route.get("/products", index);
    route.post("/products", store);
    route.get("/products/{id}", show_product);
}

pub async fn index() -> Json<Vec<Product>>{
    let products = vec![
        Product {
            id: 1,
            name: "keyboard".to_string(),
            price: 2500
        },
        Product {
            id:2,
            name: "mouse".to_string(),
            price: 8722,
        }
    ];

    Json(products)
}

#[laravel::routing::debug_handler]
pub async fn store(Json(product): Json<NewProduct>) -> Json<NewProduct> {
    Json(product)
}

pub async fn show_product(Params(id): Params<u64>) -> String{
    format!("Product id : {id}")
}
