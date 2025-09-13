pub struct Food {
    pub name: String,
    pub calories: (String,String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64
}

pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut total_cals = 0.0;
    let mut total_carbs = 0.0;
    let mut total_proteins = 0.0;
    let mut total_fats = 0.0;

    
    for food in foods {
        
        let kcal: f64 = food.calories.1.replace("kcal", "").parse().unwrap_or(0.0);
        
        
        total_cals += kcal * food.nbr_of_portions;
        total_carbs += food.carbs * food.nbr_of_portions;
        total_proteins += food.proteins * food.nbr_of_portions;
        total_fats += food.fats * food.nbr_of_portions;
    }

    
    fn round_to(x: f64) -> f64 {
        if (x * 100.0).round() % 10.0 == 0.0 {
            (x * 10.0).round() / 10.0
        } else {
            (x * 100.0).round() / 100.0
        }
    }

    
    json::object! {
        "cals" => round_to(total_cals),
        "carbs" => round_to(total_carbs),
        "proteins" => round_to(total_proteins),
        "fats" => round_to(total_fats),
    }
}
