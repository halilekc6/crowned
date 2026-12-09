//! Het platformspecifieke deel van de verbinding: Unix-socket of Windows named pipe.
//! `ipc.rs` gebruikt alleen `Stream`, `open`, `poll` en `wait_readable`.
use std::io;
use std::path::Path;
use std::time::Duration;

/// Wat er zonder te wachten op de verbinding klaarstaat.
pub enum Poll {
    /// Niets: de verbinding leeft.
    Empty,
    /// De andere kant sloot de verbinding.
    Eof,
    /// Eén byte gelezen; de rest van het frame volgt.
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

    /// Op Unix doet de read-timeout van de socket dit al.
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

    /// Windows: de pipe is gesloten door de andere kant.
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

    /// Hoeveel bytes staan er klaar, zonder ze te lezen? None = pipe gesloten.
    fn available(s: &Stream) -> io::Result<Option<u32>> {
        let mut total: u32 = 0;
        // SAFETY: geldige handle van een open File; null-buffer met grootte 0 is toegelaten.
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

    /// Een File heeft geen read-timeout: wacht met PeekNamedPipe tot er data is.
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
