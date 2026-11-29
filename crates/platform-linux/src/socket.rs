//! Conexión con los sockets de peticiones y de eventos de Hyprland.
use std::env;
use std::io::{BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use dofustabs_core::PlatformError;

const RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";
const SIGNATURE_VARIABLE: &str = "HYPRLAND_INSTANCE_SIGNATURE";
const HYPR_FOLDER: &str = "hypr";
const REQUEST_SOCKET: &str = ".socket.sock";
const EVENT_SOCKET: &str = ".socket2.sock";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

pub trait Transport {
    // Una petición y su respuesta completa
    fn request(&self, request: &str) -> Result<String, PlatformError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HyprSocket {
    folder: PathBuf,
}

impl HyprSocket {
    pub fn from_env() -> Result<Self, PlatformError> {
        let variable = |name: &str| {
            env::var(name)
                .ok()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| PlatformError::Unavailable(format!("falta {name}")))
        };
        let runtime_dir = variable(RUNTIME_DIR_VARIABLE)?;
        let signature = variable(SIGNATURE_VARIABLE)?;
        Ok(Self::in_folder(socket_folder(&runtime_dir, &signature)))
    }

    pub fn in_folder(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    // Flujo de eventos y su parada
    pub fn open_events(&self) -> Result<(BufReader<UnixStream>, EventStopper), PlatformError> {
        let stream = connect(&self.folder.join(EVENT_SOCKET))?;
        let stopper = EventStopper {
            stream: stream.try_clone().map_err(io_error)?,
        };
        Ok((BufReader::new(stream), stopper))
    }
}

impl Transport for HyprSocket {
    fn request(&self, request: &str) -> Result<String, PlatformError> {
        let mut stream = connect(&self.folder.join(REQUEST_SOCKET))?;
        stream
            .set_read_timeout(Some(REQUEST_TIMEOUT))
            .map_err(io_error)?;
        stream
            .set_write_timeout(Some(REQUEST_TIMEOUT))
            .map_err(io_error)?;
        stream.write_all(request.as_bytes()).map_err(io_error)?;
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).map_err(io_error)?;
        Ok(String::from_utf8_lossy(&reply).into_owned())
    }
}

#[derive(Debug)]
pub struct EventStopper {
    stream: UnixStream,
}

impl EventStopper {
    pub fn stop(&self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

// Carpeta de los sockets de una instancia
fn socket_folder(runtime_dir: &str, signature: &str) -> PathBuf {
    Path::new(runtime_dir).join(HYPR_FOLDER).join(signature)
}

fn connect(path: &Path) -> Result<UnixStream, PlatformError> {
    UnixStream::connect(path)
        .map_err(|error| PlatformError::Unavailable(format!("{}: {error}", path.display())))
}

fn io_error(error: std::io::Error) -> PlatformError {
    PlatformError::Io(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_socket_folder_of_an_instance() {
        assert_eq!(
            socket_folder("/run/user/1000", "11cbc6c5_1795964779"),
            PathBuf::from("/run/user/1000/hypr/11cbc6c5_1795964779")
        );
    }

    #[test]
    fn reports_a_missing_socket_as_unavailable() {
        let socket = HyprSocket::in_folder("/nonexistent/dofustabs");
        assert!(matches!(
            socket.request("j/clients"),
            Err(PlatformError::Unavailable(_))
        ));
        assert!(matches!(
            socket.open_events(),
            Err(PlatformError::Unavailable(_))
        ));
    }
}
