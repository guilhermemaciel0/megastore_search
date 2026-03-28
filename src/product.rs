/// Representa um produto no catálogo da MegaStore
#[derive(Debug, Clone)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: f64,
}

impl Product {
    /// Cria um novo produto, normalizando os campos de texto para minúsculas
    pub fn new(id: u32, name: &str, brand: &str, category: &str, price: f64) -> Self {
        Product {
            id,
            name: name.to_lowercase(),
            brand: brand.to_lowercase(),
            category: category.to_lowercase(),
            price,
        }
    }
}

impl Default for Product {
    fn default() -> Self {
        Product::new(0, "sem nome", "sem marca", "sem categoria", 0.0)
    }
}