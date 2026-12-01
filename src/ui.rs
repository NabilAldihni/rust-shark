use ratatui::{
    Frame, layout::*, style::{Color, Style}, text::{Line, Span}, widgets::{Block, BorderType, Borders, List, ListItem, Padding, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap}
};

use crate::{
    app::{App, Screen}, 
    socket::mac_address,
    parser::*,
};

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1] 
}

fn render_interface_selection_screen(app: &mut App, frame: &mut Frame) {
    if app.available_ifaces.is_empty() {
        app.fetch_interfaces();
    }

    let mut list_items = Vec::<ListItem>::new();

    for (i, iface) in app.available_ifaces.iter().enumerate() {
        // Different styling for the select iface
        if i == app.selected_iface {
            list_items.push(ListItem::new(Line::from(Span::styled(iface.name.clone(), Style::default().fg(Color::Red)))));
        } else {
            list_items.push(ListItem::new(Line::from(Span::styled(iface.name.clone(), Style::default().fg(Color::Yellow)))));
        }
    }

    let list = List::new(list_items);

    let popup_area = centered_rect(50, 50, frame.area());
    let popup_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Min(1), Constraint::Fill(1)])
        .split(popup_area);

    frame.render_widget(
        Block::default()
            .title("Select an interface")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .style(Style::default().fg(Color::Yellow)),
        popup_area
    );

    frame.render_widget(
        Paragraph::new("Press `j`, `k`, and `Enter` to select an interface to listen on.")
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center),
        popup_chunks[0]
    );
    frame.render_widget(
        list
            .style(Style::default().fg(Color::Yellow)),
        popup_chunks[1]
    );
}

fn render_capture_screen(app: &mut App, frame: &mut Frame) {
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Length(5), Constraint::Fill(1)])
        .split(frame.area());

    let follow = if app.follow_latest { "on" } else { "off" };
    let capture = if app.capture_paused { "paused" } else { "running" };
    frame.render_widget(Paragraph::new(vec![
        Line::from(format!(
            "Live capture on: {}    {capture}",
            app.interface.as_ref().unwrap().name
        )),
        Line::from("`j`/`k` line    `d`/`u` half page    `Enter` details"),
        Line::from(format!("`f` follow ({follow})    `space` pause")),
    ])
        .wrap(Wrap { trim: true })
        .block(Block::default()
            .padding(Padding::horizontal(2))
            .borders(Borders::ALL)
            .border_type(BorderType::Plain)
            .style(Style::default().fg(Color::Yellow)),
        ),
        sections[0]
    );

    if !app.capture_paused {
        for msg in app.stream.as_ref().expect("stream not set up yet").receiver.try_iter() {
            app.packets.push(parse(&msg));
        }
    }

    let number_width = app.packets.len().to_string().len().max(3);
    let list_items: Vec<ListItem> = app
        .packets
        .iter()
        .enumerate()
        .map(|(index, packet)| ListItem::new(capture_line(index + 1, number_width, packet)))
        .collect();

    let packet_block = Block::default()
        .padding(Padding::left(2))
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .style(Style::default().fg(Color::Yellow));

    let viewport_len = packet_block.inner(sections[1]).height as usize;
    app.page_rows = viewport_len as u16;
    let total = app.packets.len();

    if app.follow_latest {
        *app.packet_list_state.selected_mut() = None;
        *app.packet_list_state.offset_mut() = total.saturating_sub(viewport_len);
    } else if !list_items.is_empty() && app.packet_list_state.selected().is_none() {
        app.packet_list_state.select(Some(total - 1));
    }

    let list = List::new(list_items)
        .highlight_style(Style::default().fg(Color::Red))
        .block(packet_block);

    frame.render_stateful_widget(list, sections[1], &mut app.packet_list_state);

    if total > viewport_len && viewport_len > 0 {
        let max_scroll = total.saturating_sub(viewport_len);
        let mut scrollbar_state = ScrollbarState::new(max_scroll + 1)
            .position(app.packet_list_state.offset().min(max_scroll))
            .viewport_content_length(viewport_len);
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .style(Style::default().fg(Color::Yellow)),
            sections[1].inner(Margin { vertical: 1, horizontal: 0 }),
            &mut scrollbar_state,
        );
    }
}

fn packet_protocol(packet: &PacketLayers) -> &'static str {
    match &packet.application {
        Some(Application::Http1(_)) => return "HTTP",
        Some(Application::Dns(_)) => return "DNS",
        None => {}
    }
    match &packet.network {
        Some(Network::Arp(_)) => "ARP",
        _ => match &packet.transport {
            Some(Transport::Tcp(_)) => "TCP",
            Some(Transport::Udp(_)) => "UDP",
            Some(Transport::Icmp(_)) => "ICMP",
            _ => "unknown",
        },
    }
}

fn packet_endpoints(packet: &PacketLayers) -> (String, &'static str, String) {
    match &packet.network {
        Some(Network::Ipv4(ip)) => (ip.src.to_string(), "To: ", ip.dst.to_string()),
        Some(Network::Ipv6(ip)) => (ip.src.to_string(), "To: ", ip.dst.to_string()),
        Some(Network::Arp(arp)) => {
            let label = match arp.op_code {
                1 => "Asking: ",
                2 => "Replying: ",
                _ => "To: ",
            };
            (arp.sender_ip.to_string(), label, arp.target_ip.to_string())
        }
        None => match &packet.link {
            Some(link) => (
                mac_address(&link.src_host),
                "To: ",
                mac_address(&link.dst_host),
            ),
            None => ("unknown".to_string(), "To: ", "unknown".to_string()),
        },
    }
}

fn capture_line(number: usize, number_width: usize, packet: &PacketLayers) -> Line<'static> {
    let (src, dst_label, dst) = packet_endpoints(packet);
    Line::from(vec![
        Span::styled(
            format!("{number:>number_width$}  "),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled("Protocol: ", Style::default().bold()),
        Span::styled(packet_protocol(packet), Style::default().fg(Color::Gray)),
        Span::styled("    From: ", Style::default().bold()),
        Span::styled(src, Style::default().fg(Color::Gray)),
        Span::styled(format!("    {dst_label}"), Style::default().bold()),
        Span::styled(dst, Style::default().fg(Color::Gray)),
    ])
}

fn section_title(title: &str) -> Line<'static> {
    Line::from(Span::styled(
        title.to_string(),
        Style::default().bold().fg(Color::Yellow),
    ))
}

fn labeled(label: &str, value: &str) -> Vec<Span<'static>> {
    vec![
        Span::styled(format!("{label}: "), Style::default().bold()),
        Span::styled(value.to_string(), Style::default().fg(Color::Gray)),
    ]
}

fn spans_width(spans: &[Span]) -> usize {
    spans.iter().map(Span::width).sum()
}

fn push_field_rows(lines: &mut Vec<Line<'static>>, fields: Vec<(&str, String)>, width: usize) {
    let mut rest = fields.into_iter().peekable();
    while let Some((label, value)) = rest.next() {
        let left = labeled(label, &value);
        let left_width = spans_width(&left);
        let column = width / 2;
        let pair = rest.peek().and_then(|(next_label, next_value)| {
            let right = labeled(next_label, next_value);
            let right_width = spans_width(&right);
            (width >= 40 && left_width + 2 <= column && right_width <= column).then_some(right)
        });
        if let Some(right) = pair {
            rest.next();
            let pad = column.saturating_sub(left_width);
            let mut spans = left;
            spans.push(Span::raw(" ".repeat(pad)));
            spans.extend(right);
            lines.push(Line::from(spans));
        } else {
            lines.push(Line::from(left));
        }
    }
}

fn wrapped_row_count(lines: &[Line], width: usize) -> usize {
    lines
        .iter()
        .map(|line| {
            let line_width = line.width();
            if width == 0 || line_width == 0 {
                1
            } else {
                let rows = line_width.div_ceil(width);
                if line_width > width { rows + 1 } else { rows }
            }
        })
        .sum()
}

fn format_bytes(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "none".to_string();
    }
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn packet_detail_lines(packet: &PacketLayers, index: usize, width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    lines.push(section_title(&format!("Packet #{}", index + 1)));
    lines.push(Line::from(""));

    match &packet.link {
        Some(link) => {
            lines.push(section_title("Link (Ethernet)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("dst_host", mac_address(&link.dst_host)),
                    ("src_host", mac_address(&link.src_host)),
                    ("ether_type", format!("0x{:04x}", link.ether_type)),
                ],
                width,
            );
        }
        None => lines.push(section_title("Link (Ethernet): none")),
    }
    lines.push(Line::from(""));

    match &packet.network {
        Some(Network::Ipv4(ip)) => {
            lines.push(section_title("Network (IPv4)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("version", ip.version.to_string()),
                    ("hdr_len", ip.hdr_len.to_string()),
                    ("tos", ip.tos.to_string()),
                    ("len", ip.len.to_string()),
                    ("id", ip.id.to_string()),
                    ("offset", ip.offset.to_string()),
                    ("ttl", ip.ttl.to_string()),
                    ("protocol", ip.protocol.to_string()),
                    ("checksum", format!("0x{:04x}", ip.checksum)),
                    ("src", ip.src.to_string()),
                    ("dst", ip.dst.to_string()),
                ],
                width,
            );
        }
        Some(Network::Ipv6(ip)) => {
            lines.push(section_title("Network (IPv6)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("version", ip.version.to_string()),
                    ("traffic_class", ip.traffic_class.to_string()),
                    ("flow_label", ip.flow_label.to_string()),
                    ("len", ip.len.to_string()),
                    ("next_hdr", ip.next_hdr.to_string()),
                    ("hpl", ip.hpl.to_string()),
                    ("src", ip.src.to_string()),
                    ("dst", ip.dst.to_string()),
                ],
                width,
            );
        }
        Some(Network::Arp(arp)) => {
            lines.push(section_title("Network (ARP)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("hrd_format", arp.hrd_format.to_string()),
                    ("pro_format", format!("0x{:04x}", arp.pro_format)),
                    ("hrd_addr_len", arp.hrd_addr_len.to_string()),
                    ("pro_addr_len", arp.pro_addr_len.to_string()),
                    ("op_code", arp.op_code.to_string()),
                    ("sender_mac", mac_address(&arp.sender_mac)),
                    ("sender_ip", arp.sender_ip.to_string()),
                    ("target_mac", mac_address(&arp.target_mac)),
                    ("target_ip", arp.target_ip.to_string()),
                ],
                width,
            );
        }
        None => lines.push(section_title("Network: none")),
    }
    lines.push(Line::from(""));

    match &packet.transport {
        Some(Transport::Tcp(tcp)) => {
            lines.push(section_title("Transport (TCP)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("src_port", tcp.src_port.to_string()),
                    ("dst_port", tcp.dst_port.to_string()),
                    ("seq_num", tcp.seq_num.to_string()),
                    ("ack", tcp.ack.to_string()),
                    ("offset", tcp.offset.to_string()),
                    ("flags", format!("0x{:02x}", tcp.flags)),
                    ("window", tcp.window.to_string()),
                    ("checksum", format!("0x{:04x}", tcp.checksum)),
                    ("urg_ptr", tcp.urg_ptr.to_string()),
                    ("options", format_bytes(&tcp.options)),
                ],
                width,
            );
        }
        Some(Transport::Udp(udp)) => {
            lines.push(section_title("Transport (UDP)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("src_port", udp.src_port.to_string()),
                    ("dst_port", udp.dst_port.to_string()),
                    ("len", udp.len.to_string()),
                    ("checksum", format!("0x{:04x}", udp.checksum)),
                ],
                width,
            );
        }
        Some(Transport::Icmp(icmp)) => {
            lines.push(section_title("Transport (ICMP)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("icmp_type", icmp.icmp_type.to_string()),
                    ("icmp_code", icmp.icmp_code.to_string()),
                    ("icmp_sum", format!("0x{:04x}", icmp.icmp_sum)),
                ],
                width,
            );
        }
        None => lines.push(section_title("Transport: none")),
    }
    lines.push(Line::from(""));

    match &packet.application {
        Some(Application::Dns(dns)) => {
            lines.push(section_title("Application (DNS)"));
            push_field_rows(
                &mut lines,
                vec![
                    ("id", dns.id.to_string()),
                    ("flags", format!("0x{:04x}", dns.flags)),
                    ("qdcount", dns.qdcount.to_string()),
                    ("ancount", dns.ancount.to_string()),
                    ("nscount", dns.nscount.to_string()),
                    ("arcount", dns.arcount.to_string()),
                ],
                width,
            );
        }
        Some(Application::Http1(http)) => {
            lines.push(section_title("Application (HTTP/1)"));
            let mut fields: Vec<(&str, String)> = http
                .headers
                .iter()
                .map(|(key, value)| (key.as_str(), value.clone()))
                .collect();
            fields.push(("body", http.body.clone()));
            push_field_rows(&mut lines, fields, width);
        }
        None => lines.push(section_title("Application: none")),
    }
    lines.push(Line::from(""));
    push_field_rows(
        &mut lines,
        vec![
            ("data_offset", packet.data_offset.to_string()),
            ("payload", format_bytes(&packet.payload)),
        ],
        width,
    );
    lines
}

fn render_packet_detail_screen(app: &mut App, frame: &mut Frame) {
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Length(3), Constraint::Fill(1)])
        .split(frame.area());

    frame.render_widget(
        Paragraph::new("`j`/`k` line    `d`/`u` half page    `Esc`/`q` back")
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .padding(Padding::horizontal(2))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Plain)
                    .style(Style::default().fg(Color::Yellow)),
            ),
        sections[0],
    );

    let block = Block::default()
        .title("Packet details")
        .title_alignment(Alignment::Center)
        .padding(Padding::horizontal(1))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(Color::Yellow));

    let inner = block.inner(sections[1]);
    app.page_rows = inner.height;
    let width = inner.width as usize;
    let lines = packet_detail_lines(&app.packets[app.viewing_packet], app.viewing_packet, width);
    let max_scroll = wrapped_row_count(&lines, width.max(1))
        .saturating_sub(inner.height as usize) as u16;
    app.detail_scroll = app.detail_scroll.min(max_scroll);

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.detail_scroll, 0))
            .block(block),
        sections[1],
    );
}

pub fn render(app: &mut App, frame: &mut Frame) {
    match app.current_screen {
        Screen::ChooseInterface => render_interface_selection_screen(app, frame),
        Screen::LiveCapture => render_capture_screen(app, frame),
        Screen::PacketDetail => render_packet_detail_screen(app, frame),
    }
}
