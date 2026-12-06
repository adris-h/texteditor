use crossterm::event::KeyCode;
use std::io::{self, Write};

fn main() -> io::Result<()> {

    // raw mode to read raw bytes one at a time without needing enter to let the program handle the input
    crossterm::terminal::enable_raw_mode()
        .expect("failed to enable raw mode");


    print!("\r\n"); // start printing on a new line
    loop {
        // try and read keypresses from the user
        let event = crossterm::event::read().expect("failed to read event");
        match event {
            crossterm::event::Event::Key(key) => {
                // print each key the user types
                match key.code{
                    KeyCode::Char('q')=>{
                        println!("Pressed {:?}. Quitting the app...", key.code);
                        break
                    }
                    KeyCode::Char(c) =>{
                        print!("{}", c);
                    } ,
                    KeyCode::Backspace => print!("Backspace\r\n"),
                    KeyCode::Enter => print!("\r\n"),
                    _ => println!("Pressed {:?} which is not handled soz!\r\n", key.code)
                }
            }
            _ => println!("Tried {:?} which is not handled soz!", event)
        }
        io::stdout().flush()?; // flush once per every iteration
    }

    crossterm::terminal::disable_raw_mode()
        .expect("failed to disable raw mode");
    Ok(())
}