use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, Screen};

pub fn update(app: &mut App, key_event: KeyEvent) {
    match app.current_screen {
        Screen::ChooseInterface => match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => app.quit(),
            KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => app.quit(),
            KeyCode::Up | KeyCode::Char('k') => app.select_prev_iface(),
            KeyCode::Down | KeyCode::Char('j') => app.select_next_iface(),
            KeyCode::Enter => app.confirm_selected_iface(),
            _ => {}
        },
        Screen::LiveCapture => match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => app.quit(),
            KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => app.quit(),
            KeyCode::Up | KeyCode::Char('k') => app.select_prev_packet(),
            KeyCode::Down | KeyCode::Char('j') => app.select_next_packet(),
            KeyCode::Char('u') => app.scroll_packets(false),
            KeyCode::Char('d') => app.scroll_packets(true),
            KeyCode::Char(' ') => app.toggle_pause(),
            KeyCode::Char('f') => app.toggle_follow(),
            KeyCode::Enter => app.open_packet_detail(),
            _ => {}
        },
        Screen::PacketDetail => match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => app.close_packet_detail(),
            KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => app.quit(),
            KeyCode::Up | KeyCode::Char('k') => app.scroll_detail(false),
            KeyCode::Down | KeyCode::Char('j') => app.scroll_detail(true),
            KeyCode::Char('u') => app.scroll_detail_page(false),
            KeyCode::Char('d') => app.scroll_detail_page(true),
            _ => {}
        }
    };
}
