use std::collections::HashMap;
use std::time::{Duration, Instant};
use crate::product::Product;

/// Resultado de uma busca com metadados de desempenho
pub struct SearchResult<'a> {
    pub products: Vec<&'a Product>,
    pub duration: Duration,
    pub total_found: usize,
}

/// Catálogo de produtos com índices invertidos usando HashMap (tabela hash)
pub struct Catalog {
    /// Índice principal: ID -> Produto
    by_id: HashMap<u32, Product>,
    /// Índice invertido por palavras do nome
    by_name: HashMap<String, Vec<u32>>,
    /// Índice por categoria
    by_category: HashMap<String, Vec<u32>>,
    /// Índice por marca
    by_brand: HashMap<String, Vec<u32>>,
}

impl Catalog {
    /// Cria um novo catálogo vazio
    pub fn new() -> Self {
        Catalog {
            by_id: HashMap::new(),
            by_name: HashMap::new(),
            by_category: HashMap::new(),
            by_brand: HashMap::new(),
        }
    }

    /// Adiciona um produto ao catálogo e atualiza todos os índices
    pub fn add_product(&mut self, product: Product) {
        let id = product.id;

        // indexa cada palavra do nome (índice invertido)
        for word in product.name.split_whitespace() {
            self.by_name
                .entry(word.to_string())
                .or_insert_with(Vec::new)
                .push(id);
        }

        // indexa por categoria
        self.by_category
            .entry(product.category.clone())
            .or_insert_with(Vec::new)
            .push(id);

        // indexa por marca
        self.by_brand
            .entry(product.brand.clone())
            .or_insert_with(Vec::new)
            .push(id);

        self.by_id.insert(id, product);
    }

    /// Busca produtos pelo nome (suporta múltiplas palavras)
    pub fn search_by_name(&self, query: &str) -> Vec<&Product> {
        let query = query.to_lowercase();
        let mut result_ids: Vec<u32> = Vec::new();

        for word in query.split_whitespace() {
            if let Some(ids) = self.by_name.get(word) {
                result_ids.extend(ids);
            }
        }

        result_ids.sort();
        result_ids.dedup();

        result_ids
            .iter()
            .filter_map(|id| self.by_id.get(id))
            .collect()
    }

    /// Busca produtos por categoria com medição de tempo
    pub fn search_by_name_timed(&self, query: &str) -> SearchResult {
        let start = Instant::now();
        let products = self.search_by_name(query);
        let duration = start.elapsed();
        let total_found = products.len();
        SearchResult { products, duration, total_found }
    }

    /// Busca produtos por categoria
    pub fn search_by_category(&self, category: &str) -> Vec<&Product> {
        let category = category.to_lowercase();
        match self.by_category.get(&category) {
            Some(ids) => ids.iter().filter_map(|id| self.by_id.get(id)).collect(),
            None => vec![],
        }
    }

    /// Busca produtos por categoria com medição de tempo
    pub fn search_by_category_timed(&self, category: &str) -> SearchResult {
        let start = Instant::now();
        let products = self.search_by_category(category);
        let duration = start.elapsed();
        let total_found = products.len();
        SearchResult { products, duration, total_found }
    }

    /// Busca produtos por marca
    pub fn search_by_brand(&self, brand: &str) -> Vec<&Product> {
        let brand = brand.to_lowercase();
        match self.by_brand.get(&brand) {
            Some(ids) => ids.iter().filter_map(|id| self.by_id.get(id)).collect(),
            None => vec![],
        }
    }

    /// Busca produtos por faixa de preço
    pub fn search_by_price_range(&self, min: f64, max: f64) -> Vec<&Product> {
        self.by_id
            .values()
            .filter(|p| p.price >= min && p.price <= max)
            .collect()
    }

    /// Retorna o total de produtos no catálogo
    pub fn total_products(&self) -> usize {
        self.by_id.len()
    }

    /// Benchmark: mede o tempo médio de N buscas consecutivas
    pub fn benchmark_search(&self, query: &str, iterations: u32) -> Duration {
        let mut total = Duration::ZERO;
        for _ in 0..iterations {
            let start = Instant::now();
            let _ = self.search_by_name(query);
            total += start.elapsed();
        }
        total / iterations
    }
}

impl Default for Catalog {
    fn default() -> Self {
        Catalog::new()
    }
}