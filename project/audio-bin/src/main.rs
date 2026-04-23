use audio_lib::process::process::decode_mp3;
use audio_lib::units::source::SourceNode;
use audio_lib::units::speed::SpeedNode;
use audio_lib::units::volume::VolumeNode;
use audio_lib::pipeline::node::AudioPipeline;
use audio_lib::units::filter::FilterNode;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool,AtomicI64 , AtomicU32, Ordering};
use eframe::egui;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};


struct AudioApp {
    play_handle: Arc<AtomicBool>,
    speed_handle: Arc<AtomicU32>,
    volume_handle: Arc<AtomicU32>,
    filter_handle: Arc<AtomicU32>,
    seek_handle: Arc<AtomicI64>,
    volume_ui: f32,
    speed_ui: f32,
    filter_ui: f32,
}

impl AudioApp {
    fn new(play: Arc<AtomicBool>, speed: Arc<AtomicU32>, vol: Arc<AtomicU32>, seek: Arc<AtomicI64>, filter: Arc<AtomicU32>) -> Self {
        Self {
            play_handle: play,
            speed_handle: speed,
            volume_handle: vol,
            seek_handle: seek,
            filter_handle: filter,
            volume_ui: 1.0,
            speed_ui: 1.0,
            filter_ui: 1.0,
        }
    }
}

impl eframe::App for AudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Audio Pipeline Control");
            ui.add_space(10.0);

            
           ui.horizontal(|ui| {
                
                if ui.button("⏮ Rewind -30").clicked() {
                    self.seek_handle.store(-44100*30, Ordering::Relaxed);
                }

                let is_playing = self.play_handle.load(Ordering::Relaxed);
                if ui.button(if is_playing { "⏸ Pause" } else { "▶ Play" }).clicked() {
                    self.play_handle.store(!is_playing, Ordering::Relaxed);
                }

               
                if ui.button("⏹ Stop").clicked() {
                    self.play_handle.store(false, Ordering::Relaxed); 
                    self.seek_handle.store(-i64::MAX, Ordering::Relaxed);  
                }

                if ui.button("⏭ Forward +30").clicked() {
                    self.seek_handle.store(44100*30, Ordering::Relaxed);
                }
            });

            ui.separator();

            
            ui.label(format!("Volume: {:.2}", self.volume_ui));
            if ui.add(egui::Slider::new(&mut self.volume_ui, 0.0..=4.0)).changed() {
                self.volume_handle.store(self.volume_ui.to_bits(), Ordering::Relaxed);
            }

            ui.label(format!("Speed: {:.2}x", self.speed_ui));
            if ui.add(egui::Slider::new(&mut self.speed_ui, 0.5..=2.5)).changed() {
                self.speed_handle.store(self.speed_ui.to_bits(), Ordering::Relaxed);
            }

            ui.label(format!("Filter Cutoff: {:.2}", self.filter_ui));
            if ui.add(egui::Slider::new(&mut self.filter_ui, 0.0..=1.0)).changed() {
                self.filter_handle.store(self.filter_ui.to_bits(), Ordering::Relaxed);
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    
    let samples = Arc::new(decode_mp3("ressources/nwel.mp3"));

    let source = SourceNode::new(samples.clone());
    let seek_handle = source.get_seek_handle();
    
    let speed_node = SpeedNode::new(1.0, Box::new(source));
    let speed_handle = speed_node.get_handle();

    let filter_node = FilterNode::new(1.0, Box::new(speed_node));
    let filter_handle = filter_node.get_handle();

    let volume_node = VolumeNode::new(1.0, Box::new(filter_node));
    let volume_handle = volume_node.get_handle();
    
    let is_playing = Arc::new(AtomicBool::new(true));
    let play_handle = is_playing.clone();

    
    let host = cpal::default_host();
    let device = host.default_output_device().expect("Aucun périphérique de sortie trouvé");
    let config = device.default_output_config().expect("Impossible de récupérer la config audio");
    
    let mut pipeline = AudioPipeline::new(Box::new(volume_node));
    let is_playing_audio = is_playing.clone();

    
    let stream = device.build_output_stream(
        &config.into(),
        move |output: &mut [f32], _| {
            if is_playing_audio.load(Ordering::Relaxed) {
                for sample in output.iter_mut() {
                    *sample = pipeline.next_sample();
                }
            } else {
                for sample in output.iter_mut() { *sample = 0.0; }
            }
        },
        |err| eprintln!("Audio Stream Error: {}", err),
        None,
    ).expect("Erreur pour la création du stream");

    stream.play().expect("Erreur lors du lancement de la lecture");

    
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Rust Audio Player",
        options,
        Box::new(|_cc| {
            Box::new(AudioApp::new(play_handle, speed_handle, volume_handle, seek_handle, filter_handle))
        }),
    )
}