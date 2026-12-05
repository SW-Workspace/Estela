use std::sync::OnceLock;

use tokio::{runtime::Runtime, sync::OnceCell};

static RUNTIME: OnceLock<std::result::Result<Runtime, String>> = OnceLock::new();
static REGISTRATION: OnceCell<std::result::Result<(), String>> = OnceCell::const_new();

pub fn runtime() -> std::result::Result<&'static Runtime, String> {
    RUNTIME
        .get_or_init(|| Runtime::new().map_err(|error| error.to_string()))
        .as_ref()
        .map_err(Clone::clone)
}

pub async fn register_application() {
    let _ = registration().await;
}

pub async fn require_registered_application() -> std::result::Result<(), String> {
    registration().await.clone()
}

async fn registration() -> &'static std::result::Result<(), String> {
    REGISTRATION
        .get_or_init(|| async {
            let id = "app.estela.Estela"
                .try_into()
                .map_err(|error: ashpd::Error| error.to_string())?;
            ashpd::register_host_app(id).await.map_err(|error| {
                format!(
                    "Could not register app.estela.Estela with the portal: {error}. \
                     Install app.estela.Estela.desktop with a runnable Exec command \
                     before using global shortcuts"
                )
            })
        })
        .await
}
