//! The platform-specific part of the connection: Unix socket or Windows named pipe.
//! `ipc.rs` only uses `Stream`, `open`, `poll` and `wait_readable`.
use std::io;
use std::path::Path;
use std::time::Duration;

/// What is ready on the connection without waiting.
pub enum Poll {
    /// Nothing: the connection is alive.
    Empty,
    /// The other side closed the connection.
    Eof,
    /// One byte read; the rest of the frame follows.
    Byte(u8),
}

#[cfg(unix)]
mod imp {
    use super::Poll;
    use std::io::{self, Read};
    use std::os::unix::net::UnixStream;
    use std::path::Path;
    use std::time::Duration;

    pub type Stream = UnixStream;

    pub fn open(path: &Path) -> io::Result<Stream> {
        let s = UnixStream::connect(path)?;
        s.set_read_timeout(Some(Duration::from_secs(5)))?;
        Ok(s)
    }

    pub fn poll(s: &mut Stream) -> io::Result<Poll> {
        let mut first = [0u8; 1];
        s.set_nonblocking(true)?;
        let res = s.read(&mut first);
        s.set_nonblocking(false)?;
        match res {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(Poll::Empty),
            Ok(0) => Ok(Poll::Eof),
            Ok(_) => Ok(Poll::Byte(first[0])),
            Err(e) => Err(e),
        }
    }

    /// On Unix the socket's read timeout already does this.
    pub fn wait_readable(_s: &mut Stream, _timeout: Duration) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(windows)]
mod imp {
    use super::Poll;
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::io::{self, Read};
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use std::time::{Duration, Instant};

    pub type Stream = File;

    /// Windows: the pipe was closed by the other side.
    const ERROR_BROKEN_PIPE: i32 = 109;

    #[link(name = "kernel32")]
    extern "system" {
        fn PeekNamedPipe(
            pipe: *mut c_void,
            buffer: *mut c_void,
            buffer_size: u32,
            bytes_read: *mut u32,
            total_available: *mut u32,
            left_this_message: *mut u32,
        ) -> i32;
    }

    pub fn open(path: &Path) -> io::Result<Stream> {
        OpenOptions::new().read(true).write(true).open(path)
    }

    /// How many bytes are ready, without reading them? None = pipe closed.
    fn available(s: &Stream) -> io::Result<Option<u32>> {
        let mut total: u32 = 0;
        // SAFETY: valid handle of an open File; a null buffer of size 0 is allowed.
        let ok = unsafe {
            PeekNamedPipe(
                s.as_raw_handle() as *mut c_void,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut total,
                std::ptr::null_mut(),
            )
        };
        if ok != 0 {
            return Ok(Some(total));
        }
        let err = io::Error::last_os_error();
        if err.raw_os_error() == Some(ERROR_BROKEN_PIPE) {
            Ok(None)
        } else {
            Err(err)
        }
    }

    pub fn poll(s: &mut Stream) -> io::Result<Poll> {
        match available(s)? {
            None => Ok(Poll::Eof),
            Some(0) => Ok(Poll::Empty),
            Some(_) => {
                let mut first = [0u8; 1];
                s.read_exact(&mut first)?;
                Ok(Poll::Byte(first[0]))
            }
        }
    }

    /// A File has no read timeout: wait with PeekNamedPipe until data is available.
    pub fn wait_readable(s: &mut Stream, timeout: Duration) -> io::Result<()> {
        let end = Instant::now() + timeout;
        loop {
            match available(s)? {
                None => return Err(io::ErrorKind::UnexpectedEof.into()),
                Some(n) if n > 0 => return Ok(()),
                Some(_) if Instant::now() >= end => return Err(io::ErrorKind::TimedOut.into()),
                Some(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }
}

pub use imp::Stream;

pub fn open(path: &Path) -> io::Result<Stream> {
    imp::open(path)
}

pub fn poll(s: &mut Stream) -> io::Result<Poll> {
    imp::poll(s)
}

pub fn wait_readable(s: &mut Stream, timeout: Duration) -> io::Result<()> {
    imp::wait_readable(s, timeout)
}
