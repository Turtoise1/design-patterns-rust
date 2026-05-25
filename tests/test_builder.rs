
use design_patterns_rust::builder::{Director, Pizza, PizzaBuilder};

#[test]
fn test_pizza_builder() {

    struct Margherita;

    impl Director for Margherita {
        fn construct(builder: PizzaBuilder) -> Pizza {
            builder.dough("thin".to_string())
                .sauce("tomato".to_string())
                .toppings(vec!["cheese".to_string()])
                .build()
        }
    }

    let pizza = Margherita::construct(PizzaBuilder::new());

    assert_eq!(pizza.description(), "Pizza with thin dough and tomato sauce, toppings: cheese");
}
