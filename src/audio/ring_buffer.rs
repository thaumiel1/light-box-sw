/*
Ring buffer implementation for storing audio samples. The main thread should access this as an immutable reference.
attrs:
- `samples`: A vector that holds the audio samples.
- `capacity`: The maximum number of samples the buffer can hold.
- `head`: The current index where the next sample will be written.

methods:
- `new(capacity: usize) -> Self`: Creates a new `MonoRingBuffer`.
- `push(&mut self, sample: f32)`: Writes a sample to the buffer at the current write index and updates the index.
*/ 

pub struct MonoRingBuffer {
    samples: Vec<f32>,
    capacity: usize,
    head: usize,
}

impl MonoRingBuffer {
    pub fn new(capacity: usize) -> Self {
        // Capacity should be based off the number of samples. This'll be controlled by the calling function.
        MonoRingBuffer { samples: vec![0.0; capacity], capacity, head: 0 }
    }

    pub fn push(&mut self, sample: f32) {
        self.samples[self.head] = sample;
        self.head += 1;
        if self.head >= self.capacity {
            self.head = 0;
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circular_write_check() {
        let mut buf = MonoRingBuffer::new(5);
        buf.push(1.0);
        buf.push(2.0);
        buf.push(3.0);
        buf.push(4.0);
        buf.push(5.0);
        buf.push(6.0);
        assert_eq!(vec![6.0, 2.0, 3.0, 4.0, 5.0], buf.samples);
        assert!(buf.head == 1);
    }

    #[test]
    fn writes_in_order() {
        let mut buf = MonoRingBuffer::new(5);
        buf.push(1.0);
        buf.push(2.0);
        buf.push(3.0);
        buf.push(4.0);
        buf.push(5.0);
        assert_eq!(vec![1.0, 2.0, 3.0, 4.0, 5.0], buf.samples);
    }
}