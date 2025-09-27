#[derive(Clone,Debug)]
pub struct Car<'a> {
	pub plate_nbr: &'a str,
	pub model: &'a str,
	pub horse_power: u32,
	pub year: u32,
}

#[derive(Clone,Debug)]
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

impl<'a> Vehicle for Truck<'a> {
	fn model(&self) -> &str {
		self.model
	}
	fn year(&self) -> u32 {
		self.year
	}
}

impl<'a> Vehicle for Car<'a> {
	fn model(&self) -> &str {
		self.model
	}
	fn year(&self) -> u32 {
		self.year
	}
}

pub fn all_models<'a>(list: &'a [Box<dyn Vehicle + 'a>]) -> Vec<&'a str> {
	list.iter().map(|v| v.model()).collect()
}

pub fn all_years<'a>(list: &'a [Box<dyn Vehicle + 'a>]) -> Vec<u32> {
	list.iter().map(|v| v.year()).collect()
}