#[derive(Clone, Debug)]
pub struct AudioBuffer {
    pub samples: Vec<f32>,
}

impl AudioBuffer {
    
    pub fn new(samples: Vec<f32>) -> Self {
        Self { samples }
    }

   
    pub fn empty() -> Self {
        Self {
            samples: Vec::new(),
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
        }
    }


     pub fn scale(&self, gain: f32) -> Self {
        self.map(|s| s * gain)
    }
}