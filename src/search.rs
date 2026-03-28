use crate::catalog::Catalog;
use crate::product::Product;

/// Filtros combinados para busca avançada
pub struct SearchFilter {
    pub name: Option<String>,
    pub category: Option<String>,
    pub brand: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
}

impl SearchFilter {
    /// Cria um filtro vazio
    pub fn new() -> Self {
        SearchFilter {
            name: None,
            category: None,
            brand: None,
            min_price: None,
            max_price: None,
        }
    }
}

impl Default for SearchFilter {
    fn default() -> Self {
        SearchFilter::new()
    }
}

/// Executa uma busca combinada aplicando todos os filtros fornecidos
pub fn search<'a>(catalog: &'a Catalog, filter: &SearchFilter) -> Vec<String> {
    let candidates: Vec<&Product> = if let Some(ref name) = filter.name {
        catalog.search_by_name(name)
    } else if let Some(ref cat) = filter.category {
        catalog.search_by_category(cat)
    } else if let Some(ref brand) = filter.brand {
        catalog.search_by_brand(brand)
    } else {
        vec![]
    };

    candidates
        .into_iter()
        .filter(|p| {
            if let Some(ref cat) = filter.category {
                if p.category != cat.to_lowercase() {
                    return false;
                }
            }
            if let Some(ref brand) = filter.brand {
                if p.brand != brand.to_lowercase() {
                    return false;
                }
            }
            if let Some(min) = filter.min_price {
                if p.price < min {
                    return false;
                }
            }
            if let Some(max) = filter.max_price {
                if p.price > max {
                    return false;
                }
            }
            true
        })
        .map(|p| {
            format!(
                "[ID: {:04}] {:<30} | Marca: {:<12} | Cat: {:<12} | R$ {:.2}",
                p.id, p.name, p.brand, p.category, p.price
            )
        })
        .collect()
}