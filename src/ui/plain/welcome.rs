use std::io::{self, Write};
use crate::config::schema::Shell;

pub fn run() -> io::Result<Shell> {
    println!("Welcome to Termitur");
    println!("Your terminal, now structured.\n");
    println!("Choose your default shell:");
    println!("1) bash");
    println!("2) zsh");
    println!("3) powershell");
    println!("4) fish");
    
    let default_choice = if cfg!(target_os = "windows") { "3" } else { "1" };
    print!("Enter choice [default: {}]: ", default_choice);
    io::stdout().flush()?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let input = input.trim();
    
    let choice = if input.is_empty() { default_choice } else { input };
    
    match choice {
        "1" => Ok(Shell::Bash),
        "2" => Ok(Shell::Zsh),
        "3" => Ok(Shell::PowerShell),
        "4" => Ok(Shell::Fish),
        _ => {
            println!("Invalid choice, defaulting to bash");
            Ok(Shell::Bash)
        }
    }
}
