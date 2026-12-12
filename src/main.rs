use anyhow::Result;
use mpd::Client as MpdClient;
use nanoargs::{ArgBuilder, Opt};
use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode},
    style::{Color, Style},
    widgets::{List, ListItem, ListState},
};

fn main() -> Result<()> {
    let parser = ArgBuilder::new()
        .name(env!("CARGO_PKG_NAME"))
        .option(
            Opt::new("server")
                .placeholder("SERVER")
                .default("127.0.0.1:6600")
                .desc("MPD server address"),
        )
        .build()?;

    let args = parser.parse_env()?;
    let server = args.get_option("server").unwrap();

    let mut client = MpdClient::connect(server)?;
    let playlist = client.queue()?;

    let items: Vec<String> = playlist
        .iter()
        .map(|song| format!("  {}", song.title.as_deref().unwrap_or("Unknown title"),))
        .collect();

    let mut terminal = ratatui::init();
    let mut state = ListState::default();

    if !items.is_empty() {
        state.select(Some(0));
    }

    loop {
        terminal.draw(|frame| ui(frame, &items, &mut state))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break,

                KeyCode::Char('j') => {
                    if !items.is_empty() {
                        let i = state.selected().unwrap_or(0);
                        state.select(Some((i + 1).min(items.len() - 1)));
                    }
                }

                KeyCode::Char('k') => {
                    if !items.is_empty() {
                        let i = state.selected().unwrap_or(0);
                        state.select(Some(i.saturating_sub(1)));
                    }
                }

                KeyCode::Enter => {
                    if let Some(i) = state.selected() {
                        client.switch(i as u32)?;
                    }
                }

                _ => {}
            }
        }
    }

    ratatui::restore();
    Ok(())
}

fn ui(frame: &mut Frame, items: &[String], state: &mut ListState) {
    let list_items: Vec<ListItem> = items
        .iter()
        .map(|item| ListItem::new(item.as_str()))
        .collect();

    let list = List::new(list_items).highlight_style(Style::default().fg(Color::Rgb(24, 132, 142)));

    frame.render_stateful_widget(list, frame.area(), state);
}
