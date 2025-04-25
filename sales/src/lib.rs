#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}

impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }

    pub fn insert_item(&mut self, s: &Store, ele: String) {
        if let Some(product) = s.products.iter().find(|p| p.0 == ele) {
            self.items.push((product.0.clone(), product.1));
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        self.receipt.clear();
        let mut prices: Vec<f32> = self.items.iter().map(|item| item.1).collect();
        prices.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        
        let free_items = (prices.len() / 3) as usize;
        
        if free_items == 0 {
            self.receipt = prices.iter().map(|x| (x * 100.0).round() / 100.0).collect();
            return self.receipt.clone();
        }
        
        let discount: f32 = prices.iter().take(free_items).sum();
        let total: f32 = prices.iter().sum();
        let ratio = (total - discount) / total;
        
        self.receipt = prices
            .iter()
            .map(|&price| ((price * ratio * 100.0).round() / 100.0))
            .collect();
        
        self.receipt.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        
        self.receipt.clone()
    }
}