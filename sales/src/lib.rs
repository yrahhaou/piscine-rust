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
        if let Some(product) = s.products.iter().find(|(name, _)| *name == ele) {
            self.items.push((product.0.clone(), product.1));
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        self.receipt.clear();
        
        if self.items.len() < 3 {
            self.receipt = self.items.iter().map(|(_, price)| price.round_two()).collect();
            self.receipt.sort_by(|a, b| a.partial_cmp(b).unwrap());
            return self.receipt.clone();
        }

        let mut prices: Vec<f32> = self.items.iter().map(|(_, price)| *price).collect();
        prices.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let free_items = self.items.len() / 3;
        
        let discount_total: f32 = prices.iter().take(free_items).sum();
        
        let total_price: f32 = prices.iter().sum();
        let target_total = total_price - discount_total;
        let discount_factor = if total_price > 0.0 { target_total / total_price } else { 1.0 };

        self.receipt = prices
            .iter()
            .map(|price| (price * discount_factor).round_two())
            .collect();

        self.receipt.sort_by(|a, b| a.partial_cmp(b).unwrap());
        self.receipt.clone()
    }
}

trait RoundFloat {
    fn round_two(&self) -> f32;
}

impl RoundFloat for f32 {
    fn round_two(&self) -> f32 {
        (self * 100.0).round() / 100.0
    }
}