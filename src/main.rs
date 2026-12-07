use crossterm::{event::{self, Event, KeyCode, KeyEventKind}, cursor::{MoveLeft, MoveRight, MoveUp, MoveDown, MoveTo}, terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode}, cursor, terminal, execute};
use std::io::{self, stdout, Write};

fn main() -> io::Result<()> {
    // raw mode to receive each key press immediately without waiting for enter
    enable_raw_mode()?;

    execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))?;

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

    fn print_character(character: char){
        print!("{}", character);
    }


    // TODO: wrap the text, delete last character when cursor wrapping
    fn delete_character(delete_left: bool){
        let cursor_position = cursor::position().unwrap(); //
        let line_size = terminal::size().unwrap(); // get the total size of the terminal

        //print!("{:?}", line_size);

        if cursor_position.0 == 0 {
            // if cursor is at the very left, go up
            cursor_up();
            print!("{}", cursor::MoveToColumn(line_size.0)) // move at the end of a line
        }else {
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
    }

    // ===== Reading keypresses
    loop {
        match event::read()? {
            // try and read keypresses from the user
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {

                KeyCode::Char(c) => print_character(c),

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