
pub trait Director {
    fn construct(builder: PizzaBuilder) -> Pizza;
}

pub struct Pizza {
    dough: String,
    sauce: String,
    toppings: Vec<String>,
}

impl Pizza {
    pub fn description(&self) -> String {
        format!("Pizza with {} dough and {} sauce, toppings: {}", self.dough, self.sauce, self.toppings.join(", "))
    }
}

pub struct PizzaBuilder {
    pizza: Pizza,
}

impl PizzaBuilder {
    pub fn new() -> Self {
        Self {
            pizza: Pizza {
                dough: String::new(),
                sauce: String::new(),
                toppings: Vec::new(),
            },
        }
    }

    pub fn dough(mut self, dough: String) -> Self {
        self.pizza.dough = dough;
        self
    }

    pub fn sauce(mut self, sauce: String) -> Self {
        self.pizza.sauce = sauce;
        self
    }

    pub fn toppings(mut self, toppings: Vec<String>) -> Self {
        self.pizza.toppings = toppings;
        self
    }

    pub fn build(self) -> Pizza {
        if self.pizza.dough.is_empty() || self.pizza.sauce.is_empty() {
            panic!("Who eats pizza without dough or sauce?");
        }
        self.pizza
    }
}
