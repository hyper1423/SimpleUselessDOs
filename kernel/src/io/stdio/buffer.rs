extern crate alloc;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::{Acquire, Release};

use alloc::sync::Arc;
use alloc::vec::Vec;
use alloc::vec;
use alloc::boxed::Box;

use crate::io;
use crate::utils::sync::SpinLock;

#[derive(Debug)]
pub struct BufWriter {
    buf: Vec<u8>,
    arr: Arc<SpinLock<Vec<u8>>>,
    is_unread: Arc<AtomicBool>,
}

impl io::Write for BufWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // log::warn!("write");
        for b in buf {
            self.buf.push(*b);
            // if *b == b'\n' { self.flush()?; }
            self.flush()?;
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.arr.lock().append(&mut self.buf);
        self.is_unread.store(true, Release);
        Ok(())
    }
}


#[derive(Debug)]
struct BufReaderInner {
    arr: Arc<SpinLock<Vec<u8>>>,
    is_unread: Arc<AtomicBool>,
}

impl io::Read for BufReaderInner {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if !self.is_unread.swap(false, Acquire) { return Ok(0); }

        let mut cur = self.arr.lock();
        let len = core::cmp::min(buf.len(), cur.len());
        buf[..len].copy_from_slice(&cur[..len]);
        cur.drain(0..len);
        if !cur.is_empty() { self.is_unread.store(true, Release); }

        Ok(len)
    }
}

#[derive(Debug)]
pub struct BufReader {
    buf: Box<[u8; Self::BUFFER_SIZE]>,
    fill: usize, pos: usize,
    inner: BufReaderInner
}

impl BufReader {
    const BUFFER_SIZE: usize = 1;
}

impl io::Read for BufReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl io::BufRead for BufReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.pos == self.fill {
            use io::Read as _;
            self.fill = self.inner.read(&mut self.buf[..])?;
            self.pos = 0;
        }
        Ok(&self.buf[self.pos..self.fill])
    }

    fn consume(&mut self, amount: usize) {
        self.pos = core::cmp::min(self.pos + amount, self.fill);
    }
}

pub fn new_stream() -> (BufWriter, BufReader) {
    let arr = Arc::new(SpinLock::new(vec![]));
    let new = Arc::new(AtomicBool::new(false));
    (
        BufWriter {
            buf: vec![],
            arr: arr.clone(),
            is_unread: new.clone()
        },
        BufReader {
            buf: Box::new([0; _]),
            fill: 0,
            pos: 0,
            inner: BufReaderInner {
                arr: arr.clone(),
                is_unread: new.clone(),
            }
        }
    )
}