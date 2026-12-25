use crossterm::{event::{self, Event, KeyCode, KeyEventKind}, cursor::{MoveLeft, MoveRight, MoveUp, MoveDown, MoveTo}, terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode}, cursor, terminal, execute, ExecutableCommand};
use std::io::{self, stdout, Write};
use crossterm::terminal::DisableLineWrap;

struct Editor{
    lines: Vec<String>, // whole text - one string per line
    cursor_x: usize, // position of the cursor on the X axis
    cursor_y: usize, // position of the cursor on Y axis
}

impl Editor{
    // functions that are attached to the struct Editor

    // constructor
    fn new() -> Self{
        Editor{
            lines: vec![String::new()], // vec! builds the vector based on what is passed in
            cursor_x:0,
            cursor_y:0
        }
    }


    fn insert_character(&mut self, character: char){
        self.lines[self.cursor_y].insert(self.cursor_x, character); // picks the current line and inserts character on the position of the x cursor
        self.cursor_x += 1;
    }

    fn insert_line(&mut self){
        let rest = self.lines[self.cursor_y].split_off(self.cursor_x);
       self.lines.insert(self.cursor_y + 1, rest);
        self.cursor_y += 1;
        self.cursor_x = 0;
    }

    fn delete_character(&mut self){
        if(self.cursor_x > 0){
            self.lines[self.cursor_y].remove(self.cursor_x - 1);
            self.cursor_x -= 1;
        } else if( self.cursor_y > 0){
            let current = self.lines.remove(self.cursor_y);
            self.cursor_y -= 1;
            self.cursor_x = self.lines[self.cursor_y].len();
            self.lines[self.cursor_y].push_str(&current);
        }
    }

    // draw draw draw
    fn draw(&self) -> io::Result<()> {
        execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))?;
        for line in &self.lines {
            print!("{}\r\n", line);
        }
        execute!(stdout(), MoveTo(self.cursor_x as u16, self.cursor_y as u16))?;
        stdout().flush()
    }

    fn move_left(&mut self){
        if self.cursor_x > 0 { // if the cursor can move left - move left
            self.cursor_x -= 1;
        } else if self.cursor_y > 0{
            self.cursor_y -= 1;
            self.cursor_x = self.lines[self.cursor_y].len();
        }
    }

    fn move_right(&mut self){
        if self.cursor_x < self.lines[self.cursor_y].len(){ // if the cursor can move right - move right
            self.cursor_x += 1;
        } else if self.cursor_y + 1 < self.lines.len(){
            self.cursor_y += 1;
            self.cursor_x = 0;
        }
    }

    fn move_up(&mut self) {
        if self.cursor_y > 0 {
            self.cursor_y -= 1;
            self.cursor_x = self.cursor_x.min(self.lines[self.cursor_y].len());
        }
    }

    fn move_down(&mut self) {
        if self.cursor_y + 1 < self.lines.len() {
            self.cursor_y += 1;
            self.cursor_x = self.cursor_x.min(self.lines[self.cursor_y].len());
        }
    }


}
fn main() -> io::Result<()> {
    enable_raw_mode()?; // raw mode to receive each key press immediately without waiting for enter
    print!("\r\n"); // start printing on a new line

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
                },

                KeyCode::Enter => {
                    editor.insert_line();
                },
                KeyCode::Esc => {
                    break;
                }
                // clear a character
                KeyCode::Backspace => {
                    editor.delete_character();
                    editor.draw()?;
                },

                KeyCode::Left => {
                    editor.move_left();
                }
                KeyCode::Right => {
                    editor.move_right();

                }
                KeyCode::Up => {
                    editor.move_up();
                }
                KeyCode::Down => {
                    editor.move_down();
                }
                /*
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
        editor.draw()?;
        stdout().flush()?; // flush once per every iteration
    }

    disable_raw_mode()?;
    Ok(())
}