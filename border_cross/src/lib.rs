// lib.rs (in your crate called border_cross)

pub struct Car<'a> {
    pub plate_nbr: &'a str,
    pub model: &'a str,
    pub horse_power: u32,
    pub year: u32,
}

pub struct Truck<'a> {
    pub plate_nbr: &'a str,
    pub model: &'a str,
    pub horse_power: u32,
    pub year: u32,
    pub load_tons: u32,
}

pub trait Vehicle {
    fn model(&self) -> &str;
    fn year(&self) -> u32;
}

// Implement Vehicle trait for Car
impl<'a> Vehicle for Car<'a> {
    fn model(&self) -> &str {
        self.model
    }

    fn year(&self) -> u32 {
        self.year
    }
}

// Implement Vehicle trait for Truck
impl<'a> Vehicle for Truck<'a> {
    fn model(&self) -> &str {
        self.model
    }

    fn year(&self) -> u32 {
        self.year
    }
}

// Function that returns all models
pub fn all_models(vehicles: Vec<&dyn Vehicle>) -> Vec<&str> {
    vehicles.iter().map(|v| v.model()).collect()
}
