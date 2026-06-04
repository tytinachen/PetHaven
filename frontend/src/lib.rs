use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use serde::{Deserialize, Serialize};
use gloo_storage::{LocalStorage, Storage};

mod api;
mod pages;

use pages::login::LoginPage;
use pages::first_change_password::FirstChangePasswordPage;
use pages::home::HomePage;
use pages::dashboard::Dashboard;

pub const API_BASE: &str = "http://localhost:8080/api";

/// 把後端回傳的相對資源路徑（如 `/uploads/pets/xxx.jpg`）補上後端 origin。
/// 上傳的檔案由後端（:8080）的 DefaultServlet 提供，但前端可能跑在不同 port（如 trunk :5173），
/// 直接用相對路徑會落到前端 origin 而 404。已是完整 URL（http/https/data）或空字串則原樣回傳。
pub fn media_url(path: &str) -> String {
    if path.is_empty()
        || path.starts_with("http://")
        || path.starts_with("https://")
        || path.starts_with("data:")
    {
        return path.to_string();
    }
    // API_BASE 去掉結尾的 "/api" 即後端 origin
    let origin = API_BASE.trim_end_matches("/api");
    if path.starts_with('/') {
        format!("{}{}", origin, path)
    } else {
        format!("{}/{}", origin, path)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CurrentUser {
    pub user_id: i64,
    pub name: String,
    pub role: String,
    pub account: String,
    #[serde(default)]
    pub is_first_login: bool,
}

#[component]
pub fn App() -> impl IntoView {
    let user = RwSignal::new(Option::<CurrentUser>::None);

    // Try to restore from local storage
    if let Ok(stored) = LocalStorage::get::<String>("current_user") {
        if let Ok(u) = serde_json::from_str::<CurrentUser>(&stored) {
            user.set(Some(u));
        }
    }

    view! {
        <Router>
            <Routes fallback=|| view! { <div>"404 Not Found"</div> }>
                <Route path=path!("/") view=move || view! { <HomePage user=user /> } />
                <Route path=path!("/login") view=move || view! { <LoginPage user=user /> } />
                <Route path=path!("/first-change-password") view=move || view! { <FirstChangePasswordPage user=user /> } />
                <Route path=path!("/dashboard") view=move || view! { <Dashboard user=user /> } />
                <Route path=path!("/dashboard/*any") view=move || view! { <Dashboard user=user /> } />
            </Routes>
        </Router>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    leptos::mount::mount_to_body(App);
}
