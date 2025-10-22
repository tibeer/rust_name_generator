use rand::Rng;

fn get_random(collection: &str) -> String {
    let mut rng = rand::rng();
    
    let length = collection.len();
    let position = rng.random_range(..length);
    
    collection.chars().nth(position).map_or_else(String::new, |c| c.to_string())
}

fn get_letter(is_vowel: &bool) -> String {
    let vowels = "aeiou";
    let consonants = "bcdfghkmnpqrstvwxyz";
    
    if *is_vowel {
        get_random(&vowels)
    } else {
        get_random(&consonants)
    }
}

fn main() {
    let letters: Vec<String> = vec![
        get_letter(&false),
        get_letter(&true),
        get_letter(&false),
        get_letter(&true),
    ];
    println!("{}", letters.join(""));
}
