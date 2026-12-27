//! Run with: cargo run -p crossterm-example --bin contextual
use std::{io, time::Duration};

use crossterm::event::{self, KeyCode};
use ratatui::{
    layout::{Constraint, Layout},
    text::Line,
};
use ratatui_input_manager::{keymap, widgets::HelpBar, KeyMap};

#[derive(Default)]
struct Browse {
    selected: usize,
    switch: bool,
    quit: bool,
}

#[keymap(backend = "crossterm")]
impl Browse {
    /// Select the next item
    #[keybind(pressed(key=KeyCode::Down))]
    fn next(&mut self) {
        self.selected = (self.selected + 1) % 3;
    }

    /// Edit the selected item
    #[keybind(pressed(key=KeyCode::Tab))]
    fn edit(&mut self) {
        self.switch = true;
    }

    /// Quit
    #[keybind(pressed(key=KeyCode::Char('q')))]
    fn quit(&mut self) {
        self.quit = true;
    }
}

#[derive(Default)]
struct Edit {
    value: String,
    switch: bool,
    quit: bool,
}

#[keymap(backend = "crossterm")]
impl Edit {
    /// Enter a character
    #[keybind(pressed(key=KeyCode::Char('x')))]
    fn append(&mut self) {
        self.value.push('x');
    }

    /// Return to browsing
    #[keybind(pressed(key=KeyCode::Tab))]
    fn browse(&mut self) {
        self.switch = true;
    }

    /// Quit
    #[keybind(pressed(key=KeyCode::Esc))]
    fn quit(&mut self) {
        self.quit = true;
    }
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut browse = Browse::default();
    let mut edits = [Edit::default(), Edit::default(), Edit::default()];
    let mut editing = false;

    loop {
        terminal.draw(|frame| {
            let [content, help] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(1)])
                    .areas(frame.area());
            let text = if editing {
                format!("Editing item {}: {}", browse.selected + 1, edits[browse.selected].value)
            } else {
                format!("Browsing item {}: {}", browse.selected + 1, edits[browse.selected].value)
            };
            frame.render_widget(Line::from(text).centered(), content);
            if editing {
                frame.render_widget(HelpBar::new(Edit::KEYBINDS), help);
            } else {
                frame.render_widget(HelpBar::new(Browse::KEYBINDS), help);
            }
        })?;

        if event::poll(Duration::from_millis(100))? {
            let event = event::read()?;
            if editing {
                let edit = &mut edits[browse.selected];
                edit.handle(&event);
                if edit.quit {
                    break;
                }
                if edit.switch {
                    edit.switch = false;
                    editing = false;
                }
            } else {
                browse.handle(&event);
                if browse.quit {
                    break;
                }
                if browse.switch {
                    browse.switch = false;
                    editing = true;
                }
            }
        }
    }
    Ok(())
}
