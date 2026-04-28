#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::net::{SocketAddr, UdpSocket};

use eframe::egui;
use rosc::{encoder, OscMessage, OscPacket, OscType};

const VRCHAT_OSC_TARGET: &str = "127.0.0.1:9000";
const EYEHEIGHT_PATH: &str = "/avatar/eyeheight";

fn main() -> eframe::Result {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 340.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Scale via OSC",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::new()))),
    )
}

struct MyApp {
    eye_height: f32,
    target: SocketAddr,
    socket: Option<UdpSocket>,
    send_count: u64,
    last_status: String,
}

impl MyApp {
    fn new() -> Self {
        let target = VRCHAT_OSC_TARGET
            .parse()
            .expect("valid VRChat OSC target");

        let (socket, last_status) = match UdpSocket::bind("0.0.0.0:0") {
            Ok(socket) => (
                Some(socket),
                format!("Ready to send {EYEHEIGHT_PATH} to {target}."),
            ),
            Err(error) => (None, format!("Failed to create UDP socket: {error}")),
        };

        Self {
            eye_height: 1.0,
            target,
            socket,
            send_count: 0,
            last_status,
        }
    }

    fn send_eye_height(&mut self) {
        let Some(socket) = &self.socket else {
            self.last_status = "UDP socket is unavailable.".to_owned();
            return;
        };

        let packet = OscPacket::Message(OscMessage {
            addr: EYEHEIGHT_PATH.to_owned(),
            args: vec![OscType::Float(self.eye_height)],
        });

        match encoder::encode(&packet) {
            Ok(bytes) => match socket.send_to(&bytes, self.target) {
                Ok(_) => {
                    self.send_count += 1;
                    self.last_status = format!(
                        "Sent {:.4} to {} on {}.",
                        self.eye_height, EYEHEIGHT_PATH, self.target
                    );
                }
                Err(error) => {
                    self.last_status = format!("Failed to send OSC packet: {error}");
                }
            },
            Err(error) => {
                self.last_status = format!("Failed to encode OSC packet: {error}");
            }
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_pixels_per_point(1.4);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Scale via OSC Test");
            ui.separator();

            ui.add_sized(
                [520.0, 0.0],
                egui::Slider::new(&mut self.eye_height, 0.1..=10_000.0)
                    .text("Eye Height")
                    .logarithmic(true),
            );

            let send_clicked = ui.button("Update Scale").clicked();
            if send_clicked || ui.ctx().input(|input| input.key_pressed(egui::Key::Enter)) {
                self.send_eye_height();
            }

            ui.separator();

            egui::CollapsingHeader::new("Debug")
                .default_open(false)
                .show(ui, |ui| {
                    ui.monospace(format!("Target: {}", self.target));
                    ui.monospace(format!("Path: {EYEHEIGHT_PATH}"));
                    ui.monospace(format!("Messages sent: {}", self.send_count));
                    ui.separator();
                    ui.label(&self.last_status);
                });
        });
    }
}
