use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicI64, Ordering};

use eframe::egui;
use egui_plot::{Plot, Line, PlotPoints};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use audio_lib::process::process::decode_mp3;
use audio_lib::units::source::SourceNode;
use audio_lib::units::speed::SpeedNode;
use audio_lib::units::volume::VolumeNode;
use audio_lib::units::filter::FilterNode;
use audio_lib::pipeline::node::AudioPipeline;

struct AudioApp {
    play_handle: Arc<AtomicBool>,
    speed_handle: Arc<AtomicU32>,
    volume_handle: Arc<AtomicU32>,
    filter_handle: Arc<AtomicU32>,
    seek_handle: Arc<AtomicI64>,
    visual_buffer: Arc<Mutex<Vec<f32>>>,

    volume_ui: f32,
    speed_ui: f32,
    filter_ui: f32,
    samples_handle: Arc<Mutex<Vec<f32>>>,
}

impl AudioApp {
    fn new(
        play: Arc<AtomicBool>,
        speed: Arc<AtomicU32>,
        vol: Arc<AtomicU32>,
        seek: Arc<AtomicI64>,
        filter: Arc<AtomicU32>,
        visual_buffer: Arc<Mutex<Vec<f32>>>,
        samples: Arc<Mutex<Vec<f32>>>,
    ) -> Self {
        Self {
            play_handle: play,
            speed_handle: speed,
            volume_handle: vol,
            filter_handle: filter,
            seek_handle: seek,

            visual_buffer,

            volume_ui: 1.0,
            speed_ui: 1.0,
            filter_ui: 1.0,
            samples_handle: samples,
        }
    }
}



impl eframe::App for AudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        ctx.request_repaint();

        egui::CentralPanel::default().show(ctx, |ui| {

            ui.heading("🎧 Audio Player + Waveform");
            ui.add_space(10.0);

            ui.horizontal(|ui| {

                if ui.button("⏮ -30s").clicked() {
                    self.seek_handle.store(-44100 * 30, Ordering::Relaxed);
                }

                let playing = self.play_handle.load(Ordering::Relaxed);

                if ui.button(if playing { "⏸ Pause" } else { "▶ Play" }).clicked() {
                    self.play_handle.store(!playing, Ordering::Relaxed);
                }

                if ui.button("⏹ Stop").clicked() {
                    self.play_handle.store(false, Ordering::Relaxed);
                    self.seek_handle.store(-i64::MAX, Ordering::Relaxed);
                }

                if ui.button("⏭ +30s").clicked() {
                    self.seek_handle.store(44100 * 30, Ordering::Relaxed);
                }
            });

            ui.separator();

            ui.label("Waveform");

            Plot::new("waveform")
            .height(200.0)
            .include_y(-1.0) 
            .include_y(1.0)   
            .allow_zoom(false) 
            .allow_scroll(false)
            .show(ui, |plot_ui| {

            let buffer = self.visual_buffer.lock().unwrap();

            let points: PlotPoints = buffer
            .iter()
            .enumerate()
            .map(|(i, y)| [i as f64, *y as f64])
            .collect();

            plot_ui.line(Line::new(points));
        });

            ui.separator();

            ui.label(format!("Volume: {:.2}", self.volume_ui));
            if ui.add(egui::Slider::new(&mut self.volume_ui, 0.0..=4.0)).changed() {
                self.volume_handle.store(self.volume_ui.to_bits(), Ordering::Relaxed);
            }

            ui.label(format!("Speed: {:.2}", self.speed_ui));
            if ui.add(egui::Slider::new(&mut self.speed_ui, 0.5..=2.5)).changed() {
                self.speed_handle.store(self.speed_ui.to_bits(), Ordering::Relaxed);
            }

            ui.label(format!("Filter: {:.2}", self.filter_ui));
            if ui.add(egui::Slider::new(&mut self.filter_ui, 0.0..=1.0)).changed() {
                self.filter_handle.store(self.filter_ui.to_bits(), Ordering::Relaxed);
            }

            if ui.button("Upload").clicked() {

            let samples_handle = self.samples_handle.clone();
            let seek = self.seek_handle.clone();
            let play= self.play_handle.clone();

            std::thread::spawn(move || {

            if let Some(path) = rfd::FileDialog::new()
            .add_filter("audio", &["mp3", "wav", "m4a"])
            .pick_file()
            {
                println!("Loading...");
                seek.store(-i64::MAX, Ordering::Relaxed);
                play.store(false, Ordering::Relaxed);

                let new_samples = decode_mp3(path.to_str().unwrap());
                if let Ok(mut samples) = samples_handle.lock() {
                    *samples = new_samples;
                }

                play.store(true, Ordering::Relaxed);
                println!("Loaded!");
        }
    });
    }
        });
    }
}



fn main() -> Result<(), eframe::Error> {

    let samples = Arc::new(Mutex::new(decode_mp3("ressources/nwel.mp3")));

    let source = SourceNode::new(samples.clone());
    let seek_handle = source.get_seek_handle();

    let speed_node = SpeedNode::new(1.0, Box::new(source));
    let speed_handle = speed_node.get_handle();

    let filter_node = FilterNode::new(1.0, Box::new(speed_node));
    let filter_handle = filter_node.get_handle();

    let volume_node = VolumeNode::new(1.0, Box::new(filter_node));
    let volume_handle = volume_node.get_handle();

    let mut pipeline = AudioPipeline::new(Box::new(volume_node));

    let is_playing = Arc::new(AtomicBool::new(true));

    
    let visual_buffer: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));

    let host = cpal::default_host();
    let device = host.default_output_device()
        .expect("No audio device");

    let config = device.default_output_config()
        .expect("No config");

    let visual_buffer_audio = visual_buffer.clone();
    let is_playing_audio = is_playing.clone();

    const BLOCK_SIZE: usize = 256;

    let stream = device.build_output_stream(
        &config.into(),
        move |output: &mut [f32], _| {

            let mut block = Vec::with_capacity(BLOCK_SIZE);

            if is_playing_audio.load(Ordering::Relaxed) {

                for sample in output.iter_mut() {

                    let s = pipeline.next_sample();
                    *sample = s;

                    block.push(s);

                    if block.len() >= BLOCK_SIZE {

                        let avg = block.iter().sum::<f32>() / BLOCK_SIZE as f32;

                        if let Ok(mut buf) = visual_buffer_audio.lock() {

                            const MAX: usize = 2000;

                            if buf.len() >= MAX {
                                buf.remove(0);
                            }

                            buf.push(avg);
                        }

                        block.clear();
                    }
                }

            } else {
                for s in output.iter_mut() {
                    *s = 0.0;
                }
            }
        },
        |err| eprintln!("Audio error: {err}"),
        None,
    ).expect("stream error");

    stream.play().expect("start error");

    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Audio Player + Stable Waveform",
        options,
        Box::new(move |_cc| {
            Box::new(AudioApp::new(
                is_playing.clone(),
                speed_handle,
                volume_handle,
                seek_handle,
                filter_handle,
                visual_buffer,
                samples.clone(),
            ))
        }),
    )
}