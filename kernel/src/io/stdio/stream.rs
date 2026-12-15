extern crate alloc;
use core::default;

use alloc::vec::Vec;
use alloc::string::String;

use crate::io;

pub trait Read {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>;
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        const READ_SIZE: usize = 32;
        let mut cur = 0;
        loop {
            buf.resize(cur + READ_SIZE, 0);
            let read = self.read(&mut buf[cur..cur+READ_SIZE])?;
            if read == 0 { break; }
            cur += read;
        }
        buf.resize(cur, 0);
        Ok(cur)
    }
}

pub trait BufRead: Read {
    fn fill_buf(&mut self) -> io::Result<&[u8]>;
    fn consume(&mut self, amount: usize);

    fn read_until(&mut self, delim: u8, buf: &mut Vec<u8>) -> io::Result<usize> {
        default_read_until(self, delim, buf)
    }

    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
        struct Guard<'a> { prv_len: usize, buf: &'a mut Vec<u8> }
        impl Drop for Guard<'_> {
            fn drop(&mut self) {
                // SAFETY: self.prv_len <= buf.len()
                unsafe { self.buf.set_len(self.prv_len); }
            }
        }

        // SAFETY: buf is made sure to be valid UTF-8, and default_read_until only appends
        unsafe {
            let mut g = Guard { prv_len: buf.len(), buf: buf.as_mut_vec() };
            let res = default_read_until(self, b'\n', g.buf);
            if str::from_utf8(&g.buf[g.prv_len..]).is_err() {
                res.and_then(|_| Err(io::Error))
            } else {
                g.prv_len = g.buf.len();
                res
            }
        }
    }
}

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize>;
    fn flush(&mut self) -> io::Result<()>;
}


fn default_read_until(r: &mut (impl BufRead + ?Sized), delim: u8, buf: &mut Vec<u8>) -> io::Result<usize> {
    let mut read = 0;
    loop {
        let mut done = false;

        let avail = r.fill_buf()?;
        // (end-inclusive) + 1
        let len = match avail.iter().position(|&x| x == delim) {
            Some(x) => {
                done = true;
                x+1
            },
            None => avail.len(),
        };
        
        buf.extend_from_slice(&avail[..len]);
        r.consume(len);
        read += len;
        if done { break; }
    }
    Ok(read)
}