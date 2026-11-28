use leptos::prelude::*;
use leptos_router::{components::Outlet, hooks::use_navigate};

use crate::app::pages;

#[component]
pub fn page_wrapper(children: Children) -> impl IntoView {
    let navigate = use_navigate();

    view! {
        <main>
            <div class="page_wrapper">
                <header>
                    <button
                        class="close_button"
                        on:click=move |_| navigate(pages::explore::PAGE_PATH, Default::default())
                    >
                        X
                    </button>
                </header>
                <article>{children()}</article>
            </div>
        </main>
    }
}

#[component]
pub fn leptos_routing_page_wrapper() -> impl IntoView {
    view! {
        <PageWrapper>
            <Outlet />
        </PageWrapper>
    }
}
