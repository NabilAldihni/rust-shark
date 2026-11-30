use netdev::{get_interfaces, Interface};
use ratatui::widgets::ListState;

use crate::{
    app::Screen::*,
    parser::PacketLayers, 
    stream::StreamHandler
};

#[derive(Debug, Default)]
pub enum Screen {
    #[default]
    ChooseInterface,
    LiveCapture,
    PacketDetail
}

#[derive(Debug, Default)]
pub struct App {
    pub current_screen: Screen,

    pub available_ifaces: Vec<Interface>,
    pub selected_iface: usize,

    pub interface: Option<Interface>,
    pub packets: Vec<PacketLayers>,
    pub packet_list_state: ListState,
    pub follow_latest: bool,
    pub capture_paused: bool,
    pub page_rows: u16,
    pub viewing_packet: usize,
    pub detail_scroll: u16,
    pub should_quit: bool,

    pub stream: Option<StreamHandler>,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn fetch_interfaces(&mut self) {
        let mut ifaces = get_interfaces();
        ifaces.sort_by(|a, b| a.name.cmp(&b.name));
        self.available_ifaces = ifaces;
    }

    pub fn select_prev_iface(&mut self) {
        if self.selected_iface == 0 {
            self.selected_iface = (self.available_ifaces.len() - 1).into();
        } else {
            self.selected_iface -= 1;
        }
    }

    pub fn select_next_iface(&mut self) {
        if self.selected_iface == self.available_ifaces.len() - 1 {
            self.selected_iface = 0;
        } else {
            self.selected_iface += 1
        };
    }

    pub fn confirm_selected_iface(&mut self) {
        self.interface = Some(self.available_ifaces[self.selected_iface].clone());
        self.current_screen = LiveCapture;
        self.stream = Some(StreamHandler::new(100, &self.interface.as_ref().unwrap().name));
    }

    pub fn select_prev_packet(&mut self) {
        if self.packets.is_empty() {
            return;
        }
        if self.follow_latest {
            self.follow_latest = false;
            let last = self.packets.len() - 1;
            self.packet_list_state.select(Some(last.saturating_sub(1)));
            return;
        }
        let i = self.packet_list_state.selected().unwrap_or(0);
        if i == 0 {
            self.packet_list_state.select(Some(self.packets.len() - 1));
        } else {
            self.packet_list_state.select(Some(i - 1));
        }
    }

    pub fn select_next_packet(&mut self) {
        if self.packets.is_empty() {
            return;
        }
        if self.follow_latest {
            self.follow_latest = false;
            self.packet_list_state.select(Some(self.packets.len() - 1));
            return;
        }
        let i = self.packet_list_state.selected().unwrap_or(0);
        if i >= self.packets.len() - 1 {
            self.packet_list_state.select(Some(0));
        } else {
            self.packet_list_state.select(Some(i + 1));
        }
    }

    pub fn scroll_packets(&mut self, down: bool) {
        if self.packets.is_empty() {
            return;
        }
        let step = (self.page_rows / 2).max(1) as usize;
        let last = self.packets.len() - 1;
        let start = if self.follow_latest {
            self.follow_latest = false;
            last
        } else {
            self.packet_list_state.selected().unwrap_or(last)
        };
        let next = if down {
            start.saturating_add(step).min(last)
        } else {
            start.saturating_sub(step)
        };
        self.packet_list_state.select(Some(next));
    }

    pub fn toggle_pause(&mut self) {
        self.capture_paused = !self.capture_paused;
    }

    pub fn toggle_follow(&mut self) {
        self.follow_latest = !self.follow_latest;
        if self.follow_latest {
            *self.packet_list_state.selected_mut() = None;
        } else if !self.packets.is_empty() {
            self.packet_list_state.select(Some(self.packets.len() - 1));
        }
    }

    pub fn open_packet_detail(&mut self) {
        if self.packets.is_empty() {
            return;
        }
        let i = self.packet_list_state.selected().unwrap_or(self.packets.len() - 1);
        self.viewing_packet = i;
        self.detail_scroll = 0;
        self.current_screen = PacketDetail;
    }

    pub fn scroll_detail(&mut self, down: bool) {
        self.scroll_detail_by(1, down);
    }

    pub fn scroll_detail_page(&mut self, down: bool) {
        self.scroll_detail_by((self.page_rows / 2).max(1), down);
    }

    fn scroll_detail_by(&mut self, step: u16, down: bool) {
        if down {
            self.detail_scroll = self.detail_scroll.saturating_add(step);
        } else {
            self.detail_scroll = self.detail_scroll.saturating_sub(step);
        }
    }

    pub fn close_packet_detail(&mut self) {
        self.current_screen = LiveCapture;
    }
}
