use mchose_core::transport::{HidTransport, TransportError};

/// Records every report the Mouse sends and replays scripted replies.
#[derive(Default)]
pub struct FakeTransport {
    pub sent: Vec<Vec<u8>>,
    pub replies: std::collections::VecDeque<Vec<u8>>,
}

impl HidTransport for FakeTransport {
    fn write(&mut self, report: &[u8]) -> Result<(), TransportError> {
        self.sent.push(report.to_vec());
        Ok(())
    }

    fn read(&mut self, buf: &mut [u8], _timeout_ms: i32) -> Result<usize, TransportError> {
        match self.replies.pop_front() {
            Some(r) => {
                let n = r.len().min(buf.len());
                buf[..n].copy_from_slice(&r[..n]);
                Ok(n)
            }
            None => Err(TransportError::Timeout),
        }
    }
}
