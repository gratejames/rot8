use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use zbus::{connection::Builder, Connection, interface, Result};

struct Service {
    current_state: Arc<AtomicBool>,
}

#[interface(name = "org.gratejames.rot8")]
impl Service {
    #[zbus(property)]
    async fn set_enabled_state(&mut self, state: bool) {
        self.current_state.store(state, Ordering::Relaxed);
    }
    #[zbus(property)]
    async fn enabled_state(&self) -> bool {
        self.current_state.load(Ordering::Relaxed)
    }
}

pub async fn dbus_init() -> Result<(Connection, Arc<AtomicBool>)> {
    let cur_state = Arc::new(AtomicBool::new(true));
    let service = Service {
        current_state: Arc::clone(&cur_state),
    };

    let connection = Builder::session()
        .name("org.gratejames.rot8")
        .serve_at("/org/gratejames/rot8", service)
        .build()
        .await?;
    
    Ok((connection, cur_state))
}