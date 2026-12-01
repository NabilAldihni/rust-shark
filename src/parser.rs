use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::net::Ipv6Addr;

// Defines the ethernet layer
#[derive(Debug, Clone, Copy)]
pub struct EthernetLayer {
    pub dst_host: [u8; 6],
    pub src_host: [u8; 6],
    pub ether_type: u16
}

// Defines the ARP layer
#[derive(Debug, Clone, Copy)]
pub struct ArpLayer {
    pub hrd_format: u16,
    pub pro_format: u16,
    pub hrd_addr_len: u8,
    pub pro_addr_len: u8,
    pub op_code: u16,
    pub sender_mac: [u8; 6],
    pub sender_ip: Ipv4Addr,
    pub target_mac: [u8; 6],
    pub target_ip: Ipv4Addr
}

// Defines the IP(v4) layer
#[derive(Debug, Clone, Copy)]
pub struct Ipv4Layer {
    pub hdr_len: u8, // actually 4 bits long
    pub version: u8, // actually 4 bits long
    pub tos: u8,
    pub len: u16,
    pub id: u16,
    pub offset: u16,
    pub ttl: u8,
    pub protocol: u8,
    pub checksum: u16,
    pub src: Ipv4Addr,
    pub dst: Ipv4Addr
}

// Defines the IP(v4) layer
#[derive(Debug, Clone, Copy)]
pub struct Ipv6Layer {
    pub version: u8, // actually 4 bits long
    pub traffic_class: u8,
    pub flow_label: u32, // actually 20 bits long 
    pub len: u16,
    pub next_hdr: u8, // ie protocol
    pub hpl: u8, // ie ttl
    pub src: Ipv6Addr,
    pub dst: Ipv6Addr
}

// Defines the ICMP layer
#[derive(Debug, Clone, Copy)]
pub struct IcmpLayer {
    pub icmp_type: u8,
    pub icmp_code: u8,
    pub icmp_sum: u16
}

// Defines the TCP layer
#[derive(Debug, Clone)]
pub struct TcpLayer {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq_num: u32,
    pub ack: u32,
    pub offset: u8, // header length in num words (ie 32 bits)
    pub flags: u8,
    pub window: u16,
    pub checksum: u16,
    pub urg_ptr: u16,
    pub options: Vec<u8>
}

// Defines the UDP layer
#[derive(Debug, Clone, Copy)]
pub struct UdpLayer {
    pub src_port: u16,
    pub dst_port: u16,
    pub len: u16,
    pub checksum: u16
}

// Define the DNS layer
#[derive(Debug, Clone, Copy)]
pub struct DnsLayer {
    pub id: u16,
    pub flags: u16,
    pub qdcount: u16,
    pub ancount: u16,
    pub nscount: u16,
    pub arcount: u16
}

// Define the HTTP/1.1 layer
#[derive(Debug, Clone)]
pub struct Http1Layer {
    pub headers: HashMap<String, String>,
    pub body: String
}

// Defines the layers of a captured packet
#[derive(Debug, Default)]
pub struct PacketLayers {
    pub link: Option<EthernetLayer>, // link layer
    pub network: Option<Network>, // network layer
    pub transport: Option<Transport>, // transport layer
    pub application: Option<Application>,
    pub payload: Vec<u8>,
    pub data_offset: usize // Note: raw_packet[data_offset:] is the data body
}

// enum of currently supported network layer protocols
#[derive(Debug)]
pub enum Network { Ipv4(Ipv4Layer), Ipv6(Ipv6Layer), Arp(ArpLayer) }

// enum of currently supported transport layer protocols
#[derive(Debug)]
pub enum Transport { Tcp(TcpLayer), Udp(UdpLayer), Icmp(IcmpLayer) }

// enum of currently supported application layer protocols
#[derive(Debug)]
pub enum Application { Dns(DnsLayer), Http1(Http1Layer) }

impl EthernetLayer {

    // Parse the ethernet header and determine what is the relative
    // offset of the data body
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 14 {
            return None;
        }
        let dst_host: [u8; 6] = bytes[0..6].try_into().ok()?;
        let src_host: [u8; 6] = bytes[6..12].try_into().ok()?;
        let eth_layer = EthernetLayer {
            dst_host,
            src_host,
            ether_type: u16::from_be_bytes([bytes[12], bytes[13]])
        };
        return Some((eth_layer, 14));
    }
}

impl ArpLayer {

    // Parse the arp header and determine what is the relative
    // offset of the data body (even if this is useless since
    // arp never has a payload, just to be consistent)
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 28 {
            return None;
        }
        let sender_mac: [u8; 6] = bytes[8..14].try_into().ok()?;
        let target_mac: [u8; 6] = bytes[18..24].try_into().ok()?;
        let arp_layer = ArpLayer {
            hrd_format: u16::from_be_bytes([bytes[0], bytes[1]]),
            pro_format: u16::from_be_bytes([bytes[2], bytes[3]]),
            hrd_addr_len: bytes[4],
            pro_addr_len: bytes[5],
            op_code: u16::from_be_bytes([bytes[6], bytes[7]]),
            sender_mac,
            sender_ip: Ipv4Addr::new(bytes[14], bytes[15], bytes[16], bytes[17]),
            target_mac,
            target_ip: Ipv4Addr::new(bytes[24], bytes[25], bytes[26], bytes[27])
        };
        return Some((arp_layer, 28));
    }
}

impl Ipv4Layer {

    // Parse the ip header and determine what is the relative
    // offset of the data body
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 20 {
            return None;
        }
        let hdr_len = bytes[0] >> 4;
        let version = bytes[0] & 0x0F;
        let ip_layer = Ipv4Layer {
            hdr_len,
            version,
            tos: bytes[1],
            len: u16::from_be_bytes([bytes[2], bytes[3]]),
            id: u16::from_be_bytes([bytes[4], bytes[5]]),
            offset: u16::from_be_bytes([bytes[6], bytes[7]]),
            ttl: bytes[8],
            protocol: bytes[9],
            checksum: u16::from_be_bytes([bytes[10], bytes[11]]),
            src: Ipv4Addr::new(bytes[12], bytes[13], bytes[14], bytes[15]),
            dst: Ipv4Addr::new(bytes[16], bytes[17], bytes[18], bytes[19])
        };
        return Some((ip_layer, 20));
    }
}

impl Ipv6Layer {
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 40 {
            return None;
        }
        let version = bytes[0] >> 4;
        let traffic_class = (bytes[0] << 4) | (bytes[1] >> 4);
        let ipv6_layer = Ipv6Layer {
            version,
            traffic_class,
            flow_label: u32::from_be_bytes([0x00, bytes[1] >> 4, bytes[2], bytes[3]]),
            len: u16::from_be_bytes([bytes[4], bytes[5]]),
            next_hdr: bytes[6],
            hpl: bytes[7],
            src: Ipv6Addr::new(
                u16::from_be_bytes([bytes[8], bytes[9]]),
                u16::from_be_bytes([bytes[10], bytes[11]]),
                u16::from_be_bytes([bytes[12], bytes[13]]),
                u16::from_be_bytes([bytes[14], bytes[15]]),
                u16::from_be_bytes([bytes[16], bytes[17]]),
                u16::from_be_bytes([bytes[18], bytes[19]]),
                u16::from_be_bytes([bytes[20], bytes[21]]),
                u16::from_be_bytes([bytes[22], bytes[23]]),
            ),
            dst: Ipv6Addr::new(
                u16::from_be_bytes([bytes[24], bytes[25]]),
                u16::from_be_bytes([bytes[26], bytes[27]]),
                u16::from_be_bytes([bytes[28], bytes[29]]),
                u16::from_be_bytes([bytes[30], bytes[31]]),
                u16::from_be_bytes([bytes[32], bytes[33]]),
                u16::from_be_bytes([bytes[34], bytes[35]]),
                u16::from_be_bytes([bytes[36], bytes[37]]),
                u16::from_be_bytes([bytes[38], bytes[39]]),
            )
        };
        return Some((ipv6_layer, 40));
    }
}

impl IcmpLayer {
    // Parse the icmp header and determine what is the relative
    // offset of the data body
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 4 {
            return None;
        }
        let icmp_layer = IcmpLayer {
            icmp_type: bytes[0],
            icmp_code: bytes[1],
            icmp_sum: u16::from_be_bytes([bytes[2], bytes[3]])
        };
        return Some((icmp_layer, 4));
    }
}

impl TcpLayer {
    // Parse the tcp header and determine what is the relative
    // offset of the data body (sometimes there's no body but
    // just to be consistent we'll still return offset)
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 20 {
            return None;
        }
        let offset = bytes[12] >> 4;
        let hdr_len = offset as usize * 4;
        if offset < 5 || bytes.len() < hdr_len {
            return None;
        }
        let tcp_layer = TcpLayer {
            src_port: u16::from_be_bytes([bytes[0], bytes[1]]),
            dst_port: u16::from_be_bytes([bytes[2], bytes[3]]),
            seq_num: u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            ack: u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            offset,
            flags: bytes[13],
            window: u16::from_be_bytes([bytes[14], bytes[15]]),
            checksum: u16::from_be_bytes([bytes[16], bytes[17]]),
            urg_ptr: u16::from_be_bytes([bytes[18], bytes[19]]),
            options: bytes[20..hdr_len].to_vec(),
        };
        return Some((tcp_layer, hdr_len));
    }
}

impl UdpLayer {
    // Parse the udp header and determine what is the relative
    // offset of the data body (sometimes there's no body but
    // just to be consistent we'll still return offset)
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 8 {
            return None;
        }
        let udp_layer = UdpLayer {
            src_port: u16::from_be_bytes([bytes[0], bytes[1]]),
            dst_port: u16::from_be_bytes([bytes[2], bytes[3]]),
            len: u16::from_be_bytes([bytes[4], bytes[5]]),
            checksum: u16::from_be_bytes([bytes[6], bytes[7]])
        };
        return Some((udp_layer, 8));
    } 
}

impl DnsLayer {
    // Parse the dns header and determine what is the relative
    // offset of the data body (never has a body but
    // just to be consistent we'll still return offset)
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 12 {
            return None;
        }
        let dns_layer = DnsLayer {
            id: u16::from_be_bytes([bytes[0], bytes[1]]),
            flags: u16::from_be_bytes([bytes[2], bytes[3]]),
            qdcount: u16::from_be_bytes([bytes[4], bytes[5]]),
            nscount: u16::from_be_bytes([bytes[6], bytes[7]]),
            ancount: u16::from_be_bytes([bytes[8], bytes[9]]),
            arcount: u16::from_be_bytes([bytes[10], bytes[11]])
        };
        return Some((dns_layer, 12));
    }
}

impl Http1Layer {
    // Parse the http/1.1 header and determine what is the relative
    // offset of the data body (rest of raw packets are considered
    // the body but just to be consistent we'll still return offset)
    pub fn parse(bytes: &[u8]) -> Option<(Self, usize)> {
        let http_text: &str = std::str::from_utf8(bytes).expect("Invalid UTF-8 sequence");
        let http_split: Vec<&str> = http_text.split("\r\n\r\n").collect();
        if http_split.len() < 2 {
            return None;
        }
        let http_headers: &str = http_split[0];
        let http_body: String = http_split[1].to_owned();
        let http_map: HashMap<String, String> = http_headers
        .split("\r\n")
        .filter_map(|pair| pair.split_once(':'))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let http1_layer = Http1Layer {
            headers: http_map,
            body: http_body
        };
        return Some((http1_layer, bytes.len()))
    }
}

// parse raw bytes packet to a PacketLayers struct that contains
// all the packets layers (out of the ones that are supported)
pub fn parse(bytes: &[u8]) -> PacketLayers {
    let mut packet = PacketLayers { ..Default::default() };
    let _ = parse_helper(&mut packet, bytes);
    return packet;
}

// helper that runs the layer peeling process of the raw packet
// layer to initialize the PacketLayers struct
pub fn parse_helper(packet: &mut PacketLayers, bytes: &[u8]) -> Option<()> {
    let mut offset = 0 as usize;

    // parse the link layer
    let (eth_lyr, sum_offset) = EthernetLayer::parse(bytes)?;
    packet.link = Some(eth_lyr);
    offset += sum_offset;
    packet.data_offset = offset;

    // parse the network layer based on ethernet type
    let (network, sum_offset, protocol) = match eth_lyr.ether_type {
        0x0800 => Ipv4Layer::parse(&bytes[offset..]).map(|(l, o)| (Network::Ipv4(l), o, l.protocol)),
        0x86dd => Ipv6Layer::parse(&bytes[offset..]).map(|(l, o)| (Network::Ipv6(l), o, l.next_hdr)),
        0x0806 => ArpLayer::parse(&bytes[offset..]).map(|(l, o)| (Network::Arp(l), o, 0)),
        _ => {packet.payload = Vec::from(&bytes[offset..]); return None},
    }?;
    packet.network = Some(network);
    offset += sum_offset;
    packet.data_offset = offset;

    // parse the transport layer based on network header protocol
    let (transport, sum_offset) = match protocol {
        1 => IcmpLayer::parse(&bytes[offset..]).map(|(l, o)| (Transport::Icmp(l), o)),
        6 => TcpLayer::parse(&bytes[offset..]).map(|(l, o)| (Transport::Tcp(l), o)),
        17 => UdpLayer::parse(&bytes[offset..]).map(|(l, o)| (Transport::Udp(l), o)),
        _ => {packet.payload = Vec::from(&bytes[offset..]); return None},
    }?;
    packet.transport = Some(transport);
    offset += sum_offset;
    packet.data_offset = offset;

    // parse the application layer based on a packet content inspection
    let (application, sum_offset) = match packet.transport.as_ref()? {
        Transport::Tcp(_) => {
            let methods: &[&[u8]] = &[ 
                b"GET ", b"POST ", b"PUT ", b"HEAD ",
                b"DELETE ", b"OPTIONS ", b"PATCH ", b"CONNECT ",
                b"TRACE ", b"HTTP/1." ];
            if methods.iter().any(|s| bytes[offset..].starts_with(s)) {
                Http1Layer::parse(&bytes[offset..]).map(|(l, o)| (Application::Http1(l), o))
            }
            else {
                packet.payload = Vec::from(&bytes[offset..]);
                return None;
            }
        },
        Transport::Udp(udp) => {
            if udp.dst_port == 53 || udp.src_port == 53 {
                DnsLayer::parse(&bytes[offset..]).map(|(l, o)| (Application::Dns(l), o))
            }
            else {
                packet.payload = Vec::from(&bytes[offset..]);
                return None;
            }
        },
        _ => {packet.payload = Vec::from(&bytes[offset..]); return None},
    }?;
    packet.application = Some(application);
    offset += sum_offset;
    packet.data_offset = offset;
    packet.payload = Vec::from(&bytes[offset..]);
    return Some(());
}

// Just an example dummy function on how to use PacketLayers
pub fn dummy_print_packet(packet: PacketLayers) {
    match &packet.link {
        Some(eth) => println!("{:?} -> {:?}", eth.src_host, eth.dst_host),
        _ => println!("No link layer!")
    }
    match &packet.network {
        Some(Network::Ipv4(ip)) => println!("{} -> {}", ip.src, ip.dst),
        Some(Network::Ipv6(ip)) => println!("{} -> {}: {} and {}", ip.src, ip.dst, ip.version, ip.flow_label),
        Some(Network::Arp(arp)) => println!("ARP op {}", arp.op_code),
        _ => println!("No network layer!")
    }
    match &packet.transport {
        Some(Transport::Icmp(icmp)) => println!("Code {}, Type {}", icmp.icmp_code, icmp.icmp_type),
        Some(Transport::Tcp(tcp)) => println!("{} -> {}", tcp.src_port, tcp.dst_port),
        Some(Transport::Udp(udp)) => println!("{} -> {}", udp.src_port, udp.dst_port),
        _ => println!("No transport layer!")
    }
    match &packet.application {
        Some(Application::Http1(http1)) => println!("{:#?}\n:{}", http1.headers, http1.body),
        Some(Application::Dns(dns)) => println!("id: {} flags: {}", dns.id, dns.flags),
        _ => println!("No applicaiton layer!")
    }
    println!("payload: {:?}", packet.payload);
}
