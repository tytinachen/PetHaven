use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;
use gloo_storage::{LocalStorage, SessionStorage, Storage};
use crate::CurrentUser;
use super::member::MemberPages;
use super::frontdesk::FrontDeskPages;
use super::groomer::GroomerPages;
use super::admin::AdminPages;

fn nav_to(path: &str) {
    let window = web_sys::window().unwrap();
    let _ = window.location().set_href(path);
}

/// Pages that are valid for the given role. Guards URL parsing so e.g. a member
/// can't navigate to an admin page by editing the address bar.
fn page_allowed_for_role(role: &str, page: &str) -> bool {
    match role {
        "Member" => matches!(page,
            "appointments" | "new_appointment" | "pets" | "consultations"
            | "reviews" | "history" | "services" | "home"),
        "Front Desk" => matches!(page,
            "fd_search" | "fd_new_customer" | "fd_appointments" | "fd_new_appointment"
            | "fd_payments" | "fd_incidents" | "fd_consultations" | "fd_delivery"
            | "fd_users_unlock" | "fd_pending_confirm"),
        "Groomer" => matches!(page,
            "gr_schedule" | "gr_service_records" | "gr_pets" | "gr_incidents" | "home"),
        "Administrator" => matches!(page,
            "admin_reports" | "admin_users" | "admin_services" | "admin_rooms"
            | "admin_groomers" | "admin_appointments" | "admin_payments"
            | "admin_incidents" | "admin_audit_logs" | "admin_closures"
            | "fd_search" | "fd_new_customer" | "fd_pending_confirm"),
        _ => false,
    }
}

/// Pull the page slug out of "/dashboard" or "/dashboard/<page>".
fn page_from_pathname(pathname: &str) -> Option<String> {
    let trimmed = pathname.trim_start_matches('/');
    let mut parts = trimmed.split('/');
    if parts.next()? != "dashboard" { return None; }
    parts.next().map(|s| s.to_string()).filter(|s| !s.is_empty())
}

#[component]
pub fn Dashboard(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    // Redirect to home if not authenticated
    if user.get_untracked().is_none() {
        nav_to("/");
        return view! { <div></div> }.into_any();
    }

    // Each role lands on its most-used sub-page when nothing in the URL says otherwise.
    let role_default: &'static str = match user.get_untracked().map(|u| u.role).as_deref() {
        Some("Member")        => "appointments",
        Some("Front Desk")    => "fd_appointments",
        Some("Groomer")       => "gr_schedule",
        Some("Administrator") => "admin_reports",
        _                     => "home",
    };
    let role_str = user.get_untracked().map(|u| u.role.clone()).unwrap_or_default();

    let location = use_location();
    let navigate = use_navigate();

    // Resolve the initial page: URL > role default.
    let initial_pathname = location.pathname.get_untracked();
    let initial_page = page_from_pathname(&initial_pathname)
        .filter(|p| page_allowed_for_role(&role_str, p))
        .unwrap_or_else(|| role_default.to_string());

    let active_page = RwSignal::new(initial_page.clone());

    // If the address bar doesn't already match (e.g. user arrived at "/dashboard"
    // with no sub-path), replace the current entry so back-button targets are clean.
    if page_from_pathname(&initial_pathname).as_deref() != Some(initial_page.as_str()) {
        let opts = NavigateOptions { replace: true, scroll: false, ..Default::default() };
        navigate(&format!("/dashboard/{}", initial_page), opts);
    }

    // Sync URL → active_page. Reacts to both internal navigations and the
    // browser's back/forward buttons (leptos_router updates `location` on popstate).
    {
        let role_str = role_str.clone();
        let role_default = role_default.to_string();
        let pathname_memo = location.pathname;
        Effect::new(move |_| {
            let pathname = pathname_memo.get();
            let target = page_from_pathname(&pathname)
                .filter(|p| page_allowed_for_role(&role_str, p))
                .unwrap_or_else(|| role_default.clone());
            if active_page.get_untracked() != target {
                active_page.set(target);
            }
        });
    }

    // Sync active_page → URL. Push a new history entry whenever the sidebar (or
    // an in-page button) sets active_page to something the URL doesn't already reflect.
    {
        let navigate = navigate.clone();
        let pathname_memo = location.pathname;
        Effect::new(move |_| {
            let page = active_page.get();
            let current = pathname_memo.get_untracked();
            if page_from_pathname(&current).as_deref() == Some(page.as_str()) { return; }
            let opts = NavigateOptions { scroll: false, ..Default::default() };
            navigate(&format!("/dashboard/{}", page), opts);
        });
    }

    let do_logout = move |_| {
        spawn_local(async move {
            let _ = crate::api::post::<_, serde_json::Value>("/auth/logout", &serde_json::json!({})).await;
            let _ = LocalStorage::delete("current_user");
            let _ = LocalStorage::delete("session_token");
            // Clear session draft (Rule: 預約草稿在 session 結束後不保留)
            SessionStorage::clear();
            user.set(None);
            nav_to("/");
        });
    };

    view! {
        <div class="app-container">
            <nav class="navbar">
                <span class="navbar-brand">"🐾 Pet Haven 寵物棲所"</span>
                <div class="navbar-user">
                    <span>{move || user.get().map(|u| u.name.clone()).unwrap_or_default()}</span>
                    <span class="role-badge">{move || user.get().map(|u| role_label(&u.role)).unwrap_or_default()}</span>
                    <button class="logout-btn" on:click=do_logout>"登出"</button>
                </div>
            </nav>
            <div class="main-content">
                <aside class="sidebar">
                    {move || {
                        let role = user.get().map(|u| u.role.clone()).unwrap_or_default();
                        sidebar_for_role(&role, active_page)
                    }}
                </aside>
                <main class="content-area">
                    {move || {
                        let role = user.get().map(|u| u.role.clone()).unwrap_or_default();
                        let page = active_page.get();
                        match role.as_str() {
                            "Member" => view! { <MemberPages page=page user=user active_page=active_page /> }.into_any(),
                            "Front Desk" => view! { <FrontDeskPages page=page user=user active_page=active_page /> }.into_any(),
                            "Groomer" => view! { <GroomerPages page=page user=user active_page=active_page /> }.into_any(),
                            "Administrator" => view! { <AdminPages page=page user=user active_page=active_page /> }.into_any(),
                            _ => view! { <div class="loading">"載入中..."</div> }.into_any(),
                        }
                    }}
                </main>
            </div>
        </div>
    }.into_any()
}

fn role_label(role: &str) -> &'static str {
    match role {
        "Member" => "會員",
        "Front Desk" => "前台",
        "Groomer" => "美容師",
        "Administrator" => "管理員",
        _ => "訪客",
    }
}

fn sidebar_for_role(role: &str, active_page: RwSignal<String>) -> impl IntoView {
    match role {
        "Member" => view! {
            <div>
                <div class="sidebar-section">"會員功能"</div>
                <NavHomeBtn />
                <SidebarItem page="new_appointment" icon="calendar_month" label="建立預約"   active=active_page />
                <SidebarItem page="pets"            icon="pets"           label="寵物資料"   active=active_page />
                <SidebarItem page="appointments"    icon="list_alt"       label="管理預約"   active=active_page />
                <SidebarItem page="history"         icon="history"        label="歷史紀錄"   active=active_page />
                <SidebarItem page="services"        icon="storefront"     label="服務項目"   active=active_page />
                <SidebarItem page="reviews"         icon="star"           label="評價"       active=active_page />
                <SidebarItem page="consultations"   icon="chat_bubble"    label="聯絡我們"   active=active_page />
            </div>
        }.into_any(),
        "Front Desk" => view! {
            <div>
                <div class="sidebar-section">"前台功能"</div>
                <NavHomeBtn />
                <SidebarItem page="fd_appointments"    icon="calendar_month" label="查看每日排程" active=active_page />
                <SidebarItem page="fd_new_appointment" icon="add"            label="建立預約"     active=active_page />
                <SidebarItem page="fd_search"          icon="search"         label="顧客查詢"     active=active_page />
                <SidebarItem page="fd_new_customer"    icon="person_add"     label="建立新客戶"   active=active_page />
                <SidebarItem page="fd_payments"        icon="payments"       label="付款 / 退款"  active=active_page />
                <SidebarItem page="fd_consultations"   icon="chat_bubble"    label="回覆諮詢"     active=active_page />
                <SidebarItem page="fd_delivery"        icon="check_circle"   label="交付確認"     active=active_page />
                <SidebarItem page="fd_incidents"       icon="warning"        label="異常回報"     active=active_page />
                <SidebarItem page="fd_pending_confirm" icon="contact_phone"  label="待聯絡客戶"   active=active_page />
                <SidebarItem page="fd_users_unlock"    icon="lock_open"      label="帳號解鎖"     active=active_page />
            </div>
        }.into_any(),
        "Groomer" => view! {
            <div>
                <div class="sidebar-section">"美容師功能"</div>
                <NavHomeBtn />
                <SidebarItem page="gr_schedule"        icon="calendar_month" label="個人工作排程" active=active_page />
                <SidebarItem page="gr_pets"            icon="pets"           label="查看寵物資料" active=active_page />
                <SidebarItem page="gr_service_records" icon="edit_note"      label="提交服務紀錄" active=active_page />
                <SidebarItem page="gr_incidents"       icon="warning"        label="提交異常回報" active=active_page />
            </div>
        }.into_any(),
        "Administrator" => view! {
            <div>
                <div class="sidebar-section">"管理功能"</div>
                <NavHomeBtn />
                <SidebarItem page="admin_reports"      icon="bar_chart"      label="分析報表"     active=active_page />
                <SidebarItem page="admin_services"     icon="storefront"     label="管理服務項目"  active=active_page />
                <SidebarItem page="admin_rooms"        icon="cottage"        label="旅宿資源管理"  active=active_page />
                <SidebarItem page="admin_groomers"     icon="content_cut"    label="美容師排程"   active=active_page />
                <SidebarItem page="admin_users"        icon="group"          label="帳號與權限"   active=active_page />
                <SidebarItem page="admin_appointments" icon="list_alt"       label="所有預約"     active=active_page />
                <SidebarItem page="admin_payments"     icon="payments"       label="付款 / 退款"  active=active_page />
                <SidebarItem page="admin_closures"     icon="event_busy"     label="資源異動 / 公休" active=active_page />
                <SidebarItem page="admin_audit_logs"   icon="manage_search"  label="稽核日誌"     active=active_page />
            </div>
        }.into_any(),
        _ => view! { <div></div> }.into_any(),
    }
}

#[component]
fn NavHomeBtn() -> impl IntoView {
    view! {
        <button class="sidebar-item"
            on:click=move |_| nav_to("/")>
            <span class="ms">"home"</span>" 回到主頁"
        </button>
    }
}

#[component]
fn SidebarItem(page: &'static str, icon: &'static str, label: &'static str, active: RwSignal<String>) -> impl IntoView {
    let is_emoji = icon.starts_with(|c: char| !c.is_ascii());
    view! {
        <button
            class=move || format!("sidebar-item{}", if active.get() == page { " active" } else { "" })
            on:click=move |_| active.set(page.to_string())>
            {if is_emoji {
                view! { <span>{icon}</span> }.into_any()
            } else {
                view! { <span class="ms">{icon}</span> }.into_any()
            }}
            " "{label}
        </button>
    }
}
