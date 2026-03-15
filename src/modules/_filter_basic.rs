use nih_plug::debug::*;
use core::num;
use std::array;
use std::collections::VecDeque;
use std::f32::consts;
use std::ops::{Add, Mul, Sub};



// A very simple single sample delay
#[derive(Clone, Copy, Debug)]
pub struct SampleDelay {
    s1: f32
}
impl Default for SampleDelay {
    fn default() -> Self {
        Self {
            s1: 0.0
        }
    }
}
impl SampleDelay {
    pub fn reset(&mut self) {
        self.s1 = 0.0;
    }
    
    pub fn process (&mut self, sample: f32) -> f32 {
        let result = self.s1;
        self.s1 = sample;
        result
    }
}

// single sample delay that doesn't go through a simd type
#[derive(Clone, Copy, Debug)]
pub struct SampleDelayf32Test {
    s1: f32
}
impl SampleDelayf32Test {
    pub fn reset(&mut self) {
        self.s1 = 0.0;
    }
    pub fn process (&mut self, sample: f32) -> f32 {
        let result = self.s1;
        self.s1 = sample;
        result
    }
}

// A delay that doesn't have feedback, and is of a fixed time
#[derive(Clone, Debug)]
pub struct BuffDelay {
    time: usize,
    buffer: VecDeque<f32>
}
impl Default for BuffDelay {
    fn default() -> Self {
        Self {
            time: 0,
            buffer: VecDeque::default()
        }
    }
}
impl BuffDelay {
    pub fn initialize(&mut self, time: usize) {
        self.time = time;
        self.buffer = VecDeque::with_capacity(time);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.time).map(|_| 0.0));
    }

    pub fn process (&mut self, sample: f32) -> f32 {
        // add sample to back of queue
        
        // pop sample from front of queue, return
        self.buffer.push_back(sample);
        self.buffer.pop_front().unwrap_or(0.0)
    }
}

// a delay that does have a fixed feedback, and is of a fixed time
#[derive(Clone, Debug)]
pub struct FeedbackBuffDelay {
    time: usize,
    feedback: f32,
    buffer: VecDeque<f32>
}
impl Default for FeedbackBuffDelay {
    fn default() -> Self {
        Self {
            time: 0,
            feedback: 0.0,
            buffer: VecDeque::default()
        }
    }
}
impl FeedbackBuffDelay {
    pub fn initialize(&mut self, time: usize, feedback: f32) {
        self.time = time;
        self.feedback = feedback;
        self.buffer = VecDeque::with_capacity(time);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.time).map(|_| 0.0));
    }

    pub fn process (&mut self, sample: f32) -> f32 {
        
        // pop sample from front of queue, return
        let result = self.buffer.pop_front().unwrap_or(0.0);

        // add sample to back of queue, plus result multiplied by the feedback coeff 
        self.buffer.push_back(sample + (result * self.feedback));
        
        result
    }
}

