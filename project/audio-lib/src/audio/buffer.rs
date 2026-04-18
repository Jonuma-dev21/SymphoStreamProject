#[derive(Clone,Debug )]
pub struct AudioBuffer {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: usize,
}

impl AudioBuffer {
    
    pub fn new(samples: Vec<f32>, sample_rate: u32, channels: usize) -> Self {
        Self { samples, sample_rate, channels }
    }

   
    pub fn empty() -> Self {
        Self {
            samples: Vec::new(),
            sample_rate: 0,
            channels: 0,
        }
    }

    
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
    pub fn map<F>(&self, mut f: F) -> Self
    where
    F: FnMut(f32) -> f32,
    {
        Self {
            samples: self.samples.iter().map(|&s| f(s)).collect(),
            sample_rate: self.sample_rate,
            channels: self.channels,
        }
    }


     pub fn scale(&self, gain: f32) -> Self {
        self.map(|s| s * gain)
    }
}