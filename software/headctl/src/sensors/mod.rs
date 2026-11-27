//! Sensor drivers. Each takes a bus (or port) from `crate::hw`, so the same
//! code talks to the real chip or to the simulator.

pub mod ina226;
pub mod mlx90614;
pub mod rg9;
pub mod sht45;

/// A bus for unit tests that expects an exact list of transfers and answers
/// each with exact bytes.
#[cfg(test)]
pub mod testbus {
    use crate::hw::{Clock, I2cBus, SerialPort};
    use std::collections::VecDeque;

    pub struct Scripted {
        /// (address, bytes written, bytes to answer)
        steps: VecDeque<(u8, Vec<u8>, Vec<u8>)>,
    }

    impl Scripted {
        pub fn new(steps: Vec<(u8, Vec<u8>, Vec<u8>)>) -> Scripted {
            Scripted { steps: steps.into() }
        }
        pub fn assert_done(&self) {
            assert!(self.steps.is_empty(), "transfers not made: {:?}", self.steps);
        }
        fn next(&mut self, addr: u8, w: &[u8], rlen: usize) -> Result<Vec<u8>, String> {
            match self.steps.pop_front() {
                None => Err("no device answered (NACK)".into()),
                Some((a, ew, r)) => {
                    assert_eq!(a, addr, "wrong address");
                    assert_eq!(ew, w, "wrong bytes written");
                    assert_eq!(r.len(), rlen, "wrong read length");
                    Ok(r)
                }
            }
        }
    }

    impl I2cBus for Scripted {
        fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), String> {
            self.next(addr, bytes, 0).map(|_| ())
        }
        fn read(&mut self, addr: u8, buf: &mut [u8]) -> Result<(), String> {
            let r = self.next(addr, &[], buf.len())?;
            buf.copy_from_slice(&r);
            Ok(())
        }
        fn write_read(&mut self, addr: u8, bytes: &[u8], buf: &mut [u8]) -> Result<(), String> {
            let r = self.next(addr, bytes, buf.len())?;
            buf.copy_from_slice(&r);
            Ok(())
        }
    }

    pub struct TestClock(pub f64);
    impl Clock for TestClock {
        fn mono(&self) -> f64 {
            self.0
        }
        fn utc(&self) -> f64 {
            1_795_700_000.0 + self.0
        }
        fn sleep(&mut self, s: f64) {
            self.0 += s;
        }
    }

    /// A serial port that answers each line written with prepared bytes.
    pub struct ScriptedPort {
        pub written: Vec<u8>,
        pub answers: VecDeque<Vec<u8>>,
        pub pending: Vec<u8>,
    }
    impl ScriptedPort {
        pub fn new(answers: Vec<&[u8]>) -> ScriptedPort {
            ScriptedPort { written: vec![], answers: answers.into_iter().map(|a| a.to_vec()).collect(), pending: vec![] }
        }
    }
    impl SerialPort for ScriptedPort {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), String> {
            self.written.extend_from_slice(bytes);
            if let Some(a) = self.answers.pop_front() {
                self.pending.extend(a);
            }
            Ok(())
        }
        fn read_available(&mut self) -> Result<Vec<u8>, String> {
            Ok(std::mem::take(&mut self.pending))
        }
    }
}
