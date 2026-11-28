use netdev::{get_interfaces, Interface};
use ratatui::widgets::ListState;

use crate::{
    parser::PacketLayers, stream::StreamHandler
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
    pub viewing_packet: usize,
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
        self.available_ifaces = get_interfaces();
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
        let i = self.packet_list_state.selected().unwrap_or(0);
        if i >= self.packets.len() - 1 {
            self.packet_list_state.select(Some(0));
        } else {
            self.packet_list_state.select(Some(i + 1));
        }
    }

    pub fn open_packet_detail(&mut self) {
        if self.packets.is_empty() {
            return;
        }
        let i = self.packet_list_state.selected().unwrap_or(self.packets.len() - 1);
        self.viewing_packet = i;
        self.current_screen = PacketDetail;
    }

    pub fn close_packet_detail(&mut self) {
        self.current_screen = LiveCapture;
    }
}
