use crate::app::components::{GameUi, Overlay};
use leptos::prelude::*;
use leptos_router::components::{Router, Routes};

mod components;
mod pages;
mod utils;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <GameUi />
            <Overlay>
                <Routes fallback=|| "404 Not found!" transition=true>
                    <pages::Routes />
                </Routes>
            </Overlay>
        </Router>
    }
}
