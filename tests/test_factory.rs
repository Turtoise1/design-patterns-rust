use design_patterns_rust::factory::{Eatable, EatableProductFactory, ProductFactory};

#[test]
fn test_factory() {
    let factory = ProductFactory::new();
    let product = factory.create_product("Product 1");
    let product2 = factory.create_product("Product 2");

    assert_eq!(product.name(), "Product 1");
    assert_eq!(product2.name(), "Product 2");
}

#[test]
fn test_eatable_factory() {
    let factory = EatableProductFactory::new();
    let eatable = factory.create_eatable_product("apple");
    let eatable2 = factory.create_eatable_product("banana");

    eatable.eat();
    eatable2.eat();
}


#[test]
#[should_panic]
fn test_non_eatable() {
    let factory = EatableProductFactory::new();
    factory.create_eatable_product("shoe");
}
