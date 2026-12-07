use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    cursor::{MoveLeft, MoveRight, MoveUp, MoveDown},
};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    // raw mode to receive each key press immediately without waiting for enter
    enable_raw_mode()?;

    print!("\r\n"); // start printing on a new line
    io::stdout().flush()?;

    loop {
        match event::read()? {
            // try and read keypresses from the user
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {

                KeyCode::Char(c) => print!("{}", c),
                KeyCode::Backspace => print!("Backspace\r\n"),
                KeyCode::Enter => print!("\r\n"),

                KeyCode::Esc => {
                    print!("\r\nPressed {:?}. Quitting the app...\r\n", key.code);
                    break;
                }

                // movement
                KeyCode::Left => {print!("{}", MoveLeft(1));}
                KeyCode::Right => {print!("{}", MoveRight(1));}
                KeyCode::Up => {print!("{}", MoveUp(1));}
                KeyCode::Down => {print!("{}", MoveDown(1));}
                _ => print!("Pressed {:?} which is not handled soz!\r\n", key.code),
            },
            // key releases, resizes, mouse events, etc.
            _ => {}
        }

        io::stdout().flush()?; // flush once per every iteration
    }

    disable_raw_mode()?;
    Ok(())
}