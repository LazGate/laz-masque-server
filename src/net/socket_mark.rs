use std::io;
use std::net::SocketAddr;
use std::num::NonZeroU32;

/// Exercise the same SO_MARK and readback used by listeners without binding a port.
pub fn check_transport_socket_mark(mark: NonZeroU32) -> io::Result<()> {
    for address in ["0.0.0.0:0", "[::]:0"] {
        let address: SocketAddr = address.parse().expect("static probe address");
        let socket = socket2::Socket::new(
            socket2::Domain::for_address(address),
            socket2::Type::DGRAM,
            None,
        )?;
        apply(&socket, address, Some(mark))?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn apply(
    socket: &impl std::os::fd::AsFd,
    address: SocketAddr,
    mark: Option<NonZeroU32>,
) -> io::Result<()> {
    let Some(mark) = mark else { return Ok(()) };
    let socket = socket2::SockRef::from(socket);
    socket.set_mark(mark.get()).map_err(|error| {
        io::Error::other(format!("listener {address}: SO_MARK {mark:#x}: {error}"))
    })?;
    let actual = socket
        .mark()
        .map_err(|error| io::Error::other(format!("listener {address}: read SO_MARK: {error}")))?;
    if actual != mark.get() {
        return Err(io::Error::other(format!(
            "listener {address}: expected SO_MARK {mark:#x}, found {actual:#x}"
        )));
    }
    tracing::info!(listener = %address, expected = format_args!("{mark:#x}"), actual = format_args!("{actual:#x}"), "transport SO_MARK verified");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn apply<T>(
    _socket: &T,
    address: SocketAddr,
    mark: Option<NonZeroU32>,
) -> io::Result<()> {
    match mark {
        None => Ok(()),
        Some(mark) => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("listener {address}: SO_MARK {mark:#x} requires Linux"),
        )),
    }
}
