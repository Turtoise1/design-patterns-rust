
pub struct Product (String);

impl Product {
    pub fn name(&self) -> &str {
        &self.0
    }
}

pub trait Eatable {
    fn eat(&self);
}

impl Eatable for Product {
    fn eat(&self) {
        println!("Eating {}", self.name());
    }
}

pub struct ProductFactory {

}

impl ProductFactory {
    pub fn new() -> Self {
        Self {}
    }

    pub fn create_product(&self, name: &str) -> Product {
        Product(name.to_string())
    }
}

pub struct EatableProductFactory {
}

impl EatableProductFactory {
    pub fn new() -> Self {
        Self {}
    }

    pub fn create_eatable_product(&self, name: &str) -> Product {
        let eatable_products = vec!["apple", "banana", "orange"];

        if !eatable_products.contains(&name) {
            panic!("{} is not eatable!", name)
        }

        Product(name.to_string())
    }
}
