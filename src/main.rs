#[derive(Debug)]
struct Song {
    title: String,
    artist: String,
    rating: i64,
}

impl Song {
    fn new(title: String, artist: String, rating: i64) -> Self {
        Self {
            title,
            artist,
            rating,
        }
    }
}

#[macro_export]
macro_rules! query {
    ( from $db:ident select $( $field:ident ),+ ) => {
        $db.iter().map(|i| ($(i.$field.clone()),+)).collect()
    };
    ( from $db:ident select $( $field:ident ),+ where $( $test_field:ident = $value:literal) and + ) => {
        $db.iter()
        .filter(|i| ( $(i.$test_field == $value)&&+ ))
        .map(|i| ($(i.$field.clone()),+)).collect()
    };
    ( from $db:ident select $( $field:ident ),+ where $($where_tree:tt)+ ) => {
        $db.into_iter()
            .filter( |i| where_clause!(i; $($where_tree)+) )
            .map( |i| ($( i.$field, )+) ).collect()
    };
}

#[macro_export]
macro_rules! where_clause {
    ( $i:ident; $test_field:ident $comp:tt $value:literal ) => {
        $i.$test_field $comp $value
    };

    ( $i:ident; $test_field:ident $comp:tt $value:literal and $($tail:tt)+ ) => {
        $i.$test_field $comp $value && where_clause!($i; $($tail)+)
    };

    ( $i:ident; $test_field:ident $comp:tt $value:literal or $($tail:tt)+ ) => {
        $i.$test_field $comp $value || where_clause!($i; $($tail)+)
    };
}

fn main() {
    let db = vec![
        Song::new("Hate Me".to_string(), "Blue October".to_string(), 9),
        Song::new("Not Like Us".to_string(), "Kendrick Lamar".to_string(), 10),
        Song::new("Bad Dreams".to_string(), "Teddy Swims".to_string(), 10),
        Song::new(
            "Rockin' the Suburbs".to_string(),
            "Ben Folds".to_string(),
            6,
        ),
        Song::new("Lateralus".to_string(), "Tool".to_string(), 8),
        Song::new("Lose Control".to_string(), "Teddy Swims".to_string(), 9),
        Song::new("Come as you are".to_string(), "Nirvana".to_string(), 9),
    ];

    let results: Vec<(String, i64)> =
        query![from db select title, rating where rating = 10 and artist = "Teddy Swims"];
    println!("{:#?}", results);

    let results: Vec<(String, i64)> =
        query!(from db select title, rating where rating > 9 or artist == "Tool");
    println!("{:#?}", results);
}
