use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    cursor::{MoveLeft, MoveRight, MoveUp, MoveDown},
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    // raw mode to receive each key press immediately without waiting for enter
    enable_raw_mode()?;

    print!("\r\n"); // start printing on a new line
    io::stdout().flush()?;


    // ===== Helper functions
    fn cursor_left(){
        {print!("{}", MoveLeft(1));}
    }

    fn cursor_right(){
        {print!("{}", MoveRight(1));}
    }

    fn cursor_up(){
        {print!("{}", MoveUp(1));}
    }

    fn cursor_down(){
        {print!("{}", MoveDown(1));}
    }

    fn delete_character(delete_left: bool){
        if delete_left {
            cursor_left();
            print!(" ");
            cursor_left();
        } else {
            cursor_right();
            println!(" ");
            cursor_right();
        }
    }

    loop {
        match event::read()? {
            // try and read keypresses from the user
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {

                KeyCode::Char(c) => print!("{}", c),

                // Clear a letter
                KeyCode::Backspace => {
                    delete_character(true);
                },
                KeyCode::Enter => print!("\r\n"),

                KeyCode::Esc => {
                    print!("\r\nPressed {:?}. Quitting the app...\r\n", key.code);
                    break;
                }
                // movement
                KeyCode::Left => {cursor_left();}
                KeyCode::Right => {cursor_right();}
                KeyCode::Up => {cursor_up();}
                KeyCode::Down => {cursor_down();}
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