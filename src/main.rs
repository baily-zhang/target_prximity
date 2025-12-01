use std::io;
struct Player {
    name: String,
    score: u32,
}

trait Printable {
    fn to_string(&self) -> String;
}

impl Printable for Player {
    fn to_string(&self) -> String {
        format!("{} ({})", self.name, self.score)
    }
}

fn collect_input<T: std::str::FromStr>(prompt: &str) -> T {
    loop {
        println!("{}", prompt);
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input) // read line how it works?
            .expect("failed to read input");

        match input.trim().parse() {
            Ok(value) => return value, // why i need to explictly write return here?
            Err(_) => continue,
        }
    }
}

fn collect_players() -> Vec<Player> {
    let mut players = Vec::new();
    let mut num_players = 0;

    loop {
        num_players = collect_input("how many player (>= 2)?");
        if num_players < 2 {
            println!("Invalid! please try again!");
            continue;
        } else {
            break;
        }
    }
    for i in 1..=num_players {
        let name = collect_input(format!("player {} name:", i).as_str());
        players.push(Player { name, score: 0 });
    }

    players
}
fn main() {}
