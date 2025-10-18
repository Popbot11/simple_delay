use nih_plug::debug::*;
use std::array;
use std::collections::VecDeque;
use std::f32::consts;
use std::ops::{Add, Mul, Sub};


// A very simple single sample delay
#[derive(Clone, Copy, Debug)]
pub struct SampleDelay<T> {
    s1: T
}
impl<T: SimdType> Default for SampleDelay<T> {
    fn default() -> Self {
        Self {
            s1: T::from_f32(0.0)
        }
    }
}
impl<T: SimdType> SampleDelay<T> {
    pub fn reset(&mut self) {
        self.s1 = T::from_f32(0.0);
    }
    
    pub fn process (&mut self, sample: T) -> T {
        let result = self.s1;
        self.s1 = sample;
        result
    }
}


// A delay that doesn't have feedback, and is of a fixed time
#[derive(Clone, Debug)]
pub struct BuffDelay<T> {
    time: usize,
    buffer: VecDeque<T>
}
impl<T:SimdType> Default for BuffDelay<T> {
    fn default() -> Self {
        Self {
            time: 0,
            buffer: VecDeque::default()
        }
    }
}
impl<T: SimdType> BuffDelay<T> {
    pub fn initialize(&mut self, time: usize) {
        self.time = time;
        self.buffer = VecDeque::with_capacity(time);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.time).map(|_| T::from_f32(0.0)));
    }

    pub fn process (&mut self, sample: T) -> T {
        // add sample to back of queue
        
        // pop sample from front of queue, return
        self.buffer.push_back(sample);
        self.buffer.pop_front().unwrap_or(T::from_f32(0.0))
    }
}

// a delay that does have a fixed feedback, and is of a fixed time
#[derive(Clone, Debug)]
pub struct FeedbackBuffDelay<T> {
    time: usize,
    feedback: f32,
    buffer: VecDeque<T>
}
impl<T:SimdType> Default for FeedbackBuffDelay<T> {
    fn default() -> Self {
        Self {
            time: 0,
            feedback: 0.0,
            buffer: VecDeque::default()
        }
    }
}
impl<T: SimdType> FeedbackBuffDelay<T> {
    pub fn initialize(&mut self, time: usize, feedback: f32) {
        self.time = time;
        self.feedback = feedback;
        self.buffer = VecDeque::with_capacity(time);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.time).map(|_| T::from_f32(0.0)));
    }

    pub fn process (&mut self, sample: T) -> T {
        
        // pop sample from front of queue, return
        let result = self.buffer.pop_front().unwrap_or(T::from_f32(0.0));

        // add sample to back of queue, plus result multiplied by the feedback coeff 
        self.buffer.push_back(sample + (result * T::from_f32(self.feedback)));
        
        result
    }
}

// a delay that does not have a fixed time or feedback
#[derive(Clone, Debug)]
pub struct VariableDelay<T> {
    sample_rate: usize,
    max_time: usize,
    time: usize,
    tap_in_pos: usize,
    tap_out_pos: usize,
    feedback: f32,
    buffer: Vec<T>
}
impl<T:SimdType> Default for VariableDelay<T> {
    fn default() -> Self {
        Self {
            sample_rate: 0,
            max_time: 0,
            time: 0,
            tap_in_pos: 0,
            tap_out_pos: 0,
            feedback: 0.0,
            buffer: Vec::default()
        }
    }
}
impl<T: SimdType> VariableDelay<T> {
    // no idea why sample rate is a float; it's stored that way in the high level buffer context stuff. max time is in milliseconds. 
    pub fn initialize(&mut self, sample_rate: usize, max_time: usize ) {
        self.sample_rate = sample_rate;
        self.max_time = (((max_time  / 1000) * sample_rate)) as usize;
        self.buffer = Vec::with_capacity(self.max_time + 1);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.max_time + 1).map(|_| T::from_f32(0.0)));
    }
    pub fn process (&mut self, sample: T, time_ms: f32, feedback: f32) -> T {
        // convert milliseconds to samples (floor), sample_rate is usize so cast to f32
        self.time = (((time_ms / 1000.0) * (self.sample_rate as f32)).floor()) as usize;

        // in / out
        let result = self.buffer[self.tap_out_pos];
        self.buffer[self.tap_in_pos] = sample + (result * T::from_f32(feedback));
        
        // circulate buffer
        // issue here is that time needs to be rounded up to the nearest integer, but i'm having some issues importing that crate. 

        self.tap_in_pos = (self.tap_in_pos + 1) % self.max_time;
        
        self.tap_out_pos = (self.tap_in_pos - self.time + self.max_time) % self.max_time;
        self.buffer[(self.tap_out_pos - 1 + self.max_time) % self.max_time] = T::from_f32(0.0);

        result + sample
    }
}


// Simd impl stuff
pub trait SimdType:
    Mul<Output = Self> + Sub<Output = Self> + Add<Output = Self> + Copy + Sized
{
    fn from_f32(value: f32) -> Self;
}
impl SimdType for f32 {
    #[inline(always)]
    fn from_f32(value: f32) -> Self {
        value
    }
}