use crossterm::{event::{self, Event, KeyCode, KeyEventKind}, cursor::{MoveLeft, MoveRight, MoveUp, MoveDown, MoveTo}, terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode}, cursor, terminal, execute};
use std::io::{self, stdout, Write};
use crossterm::terminal::DisableLineWrap;

// the idea: the program owns the text, the screen is only a picture of it, redrawn after every key press
// steps: 1. wait for a key. 2. change the editor state (text and cursor). 3. redraw everything from that state.

struct Editor{
    lines: Vec<String>,
    cursor_x: usize,
    cursor_y: usize,
}

impl Editor{
    fn new() -> Self{
        Editor{lines:vec![String::new()],cursor_x:0,cursor_y:0}
    }
    fn insert_character(&mut self, character: char){
        self.lines[self.cursor_y].insert(self.cursor_x, character);
        self.cursor_x += 1;
    }

    fn draw(&self) -> io::Result<()> {
        execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))?;
        for line in &self.lines {
            print!("{}\r\n", line);
        }
        execute!(stdout(), MoveTo(self.cursor_x as u16, self.cursor_y as u16))?;
        stdout().flush()
    }
}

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

fn main() -> io::Result<()> {
    enable_raw_mode()?; // raw mode to receive each key press immediately without waiting for enter

    print!("\r\n"); // start printing on a new line


    // TODO: wrap the text, delete last character when cursor wrapping
    fn delete_character(delete_left: bool){
        let cursor_position = cursor::position().unwrap(); //
        let line_size = terminal::size().unwrap(); // get the total size of the terminal

        if cursor_position.0 == 0 {
            cursor_up(); // if cursor is at the very left, go up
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

    let mut editor = Editor::new();
    editor.draw()?;

    // ===== Reading keypresses
    loop {
        match event::read()? {
            // try and read keypresses from the user
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {

                // print a character
                KeyCode::Char(c) => {
                    editor.insert_character(c);
                    editor.draw()?;
                },

                /*
                // clear a character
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
                */
                _ => print!("Pressed {:?} which is not handled soz!\r\n", key.code),
            },
            // key releases, resizes, mouse events, etc.
            _ => {}
        }

        stdout().flush()?; // flush once per every iteration
    }

    disable_raw_mode()?;
    Ok(())
}