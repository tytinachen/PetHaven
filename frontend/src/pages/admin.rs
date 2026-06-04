use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};
use crate::{CurrentUser, api};
use super::member::status_badge_class;

#[component]
pub fn AdminPages(
    page: String,
    user: RwSignal<Option<CurrentUser>>,
    active_page: RwSignal<String>,
) -> impl IntoView {
    match page.as_str() {
        "admin_reports" => view! { <AdminReports /> }.into_any(),
        "admin_users" => view! { <AdminUsers /> }.into_any(),
        "admin_services" => view! { <AdminServices /> }.into_any(),
        "admin_rooms" => view! { <AdminRooms /> }.into_any(),
        "admin_groomers" => view! { <AdminGroomers /> }.into_any(),
        "admin_appointments" => view! { <AdminAppointments /> }.into_any(),
        "admin_payments" => view! { <AdminPayments /> }.into_any(),
        "admin_incidents" => view! { <AdminIncidents /> }.into_any(),
        "admin_audit_logs" => view! { <AdminAuditLogs /> }.into_any(),
        "admin_closures" => view! { <AdminClosures /> }.into_any(),
        "fd_search" => view! { <AdminUserSearch /> }.into_any(),
        "fd_new_customer" => view! { <AdminNewCustomer /> }.into_any(),
        // FR-AD-07-A: 管理員亦可檢視「待聯絡客戶」清單（與櫃檯共用元件）
        "fd_pending_confirm" => view! { <super::frontdesk::FdPendingConfirm /> }.into_any(),
        _ => view! {
            <div>
                <h1 class="page-title">"管理員控制台"</h1>
                <div class="stats-grid">
                    <div class="stat-card"><div class="stat-number">"⚙️"</div><div class="stat-label">"系統管理"</div></div>
                </div>
                <div class="alert alert-info">"請從左側選單選擇功能"</div>
            </div>
        }.into_any(),
    }
}

#[component]
fn AdminUsers() -> impl IntoView {
    let users: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let show_form = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let role = RwSignal::new("Front Desk".to_string());
    let phone = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    // 查詢與篩選
    let query = RwSignal::new(String::new());
    let role_filter = RwSignal::new(String::new()); // "", "Front Desk", "Groomer"

    let load = move || {
        let q = query.get();
        let rf = role_filter.get();
        spawn_local(async move {
            let mut url = String::from("/users");
            let mut params: Vec<String> = vec![];
            if !q.trim().is_empty() {
                params.push(format!("q={}", urlencode(q.trim())));
            }
            if !rf.is_empty() {
                params.push(format!("role={}", urlencode(&rf)));
            }
            if !params.is_empty() {
                url.push('?');
                url.push_str(&params.join("&"));
            }
            if let Ok(v) = api::get::<Value>(&url).await {
                users.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_create_staff = move |_| {
        let nm = name.get();
        let ph = phone.get();
        let r = role.get();
        if nm.trim().is_empty() { error.set("姓名為必填".to_string()); return; }
        if ph.trim().is_empty() { error.set("電話為必填".to_string()); return; }
        spawn_local(async move {
            let body = json!({ "name": nm, "role": r, "phone": ph });
            match api::post::<_, Value>("/users/staff", &body).await {
                Ok(resp) => {
                    let acct = resp["account"].as_str().unwrap_or("").to_string();
                    let pwd  = resp["defaultPassword"].as_str().unwrap_or("").to_string();
                    msg.set(format!(
                        "員工帳號已建立。帳號：{}、預設密碼：{}（首次登入會強制改密碼）", acct, pwd
                    ));
                    show_form.set(false);
                    name.set(String::new());
                    phone.set(String::new());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    let do_toggle_status = move |user_id: i64, current_status: String| {
        let new_status = if current_status == "啟用" { "停用".to_string() } else { "啟用".to_string() };
        spawn_local(async move {
            let body = json!({ "status": new_status });
            match api::put::<_, Value>(&format!("/users/{}/status", user_id), &body).await {
                Ok(_) => { msg.set("狀態已更新".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <div class="flex justify-between items-center mb-2">
                <h1 class="page-title" style="margin-bottom:0">"員工帳號管理"</h1>
                <button class="btn btn-primary" on:click=move |_| show_form.update(|v| *v = !*v)>
                    {move || if show_form.get() { "取消" } else { "+ 建立員工帳號" }}
                </button>
            </div>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if show_form.get() {
                view! {
                    <div class="card">
                        <div class="card-title">"建立員工帳號"</div>
                        <div class="text-muted" style="font-size:0.85rem;margin-bottom:0.75rem">
                            "只需填寫姓名、角色與電話。系統會自動分配帳號（fd / gr + 4 位流水號），"
                            "預設密碼為「PetHaven + 職稱大寫(FD/GR) + 手機末 3 碼」（例：PetHavenFD001）。"
                            <br/>
                            "員工首次登入會被強制要求修改密碼，新密碼不可與預設密碼相同，且須符合密碼規則（至少 8 字元、含大小寫字母與數字）。"
                        </div>
                        <div class="grid-2">
                            <div class="form-group"><label>"姓名 *"</label>
                                <input type="text" placeholder="員工姓名"
                                    prop:value=move || name.get()
                                    on:input=move |e| name.set(event_target_value(&e)) /></div>
                            <div class="form-group"><label>"角色 *"</label>
                                <select on:change=move |e| role.set(event_target_value(&e))>
                                    <option value="Front Desk">"前台"</option>
                                    <option value="Groomer">"美容師"</option>
                                </select>
                            </div>
                            <div class="form-group"><label>"手機號碼 *"</label>
                                <input type="tel" placeholder="09xxxxxxxx"
                                    prop:value=move || phone.get()
                                    on:input=move |e| phone.set(event_target_value(&e)) /></div>
                        </div>
                        <button class="btn btn-success" on:click=do_create_staff>"建立帳號"</button>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div style="display:flex;gap:0.25rem;align-items:center">
                    <select style="width:110px;flex-shrink:0"
                        on:change=move |e| { role_filter.set(event_target_value(&e)); load(); }>
                        <option value="">"全部角色"</option>
                        <option value="Front Desk">"前台"</option>
                        <option value="Groomer">"美容師"</option>
                    </select>
                    <input type="text" placeholder="搜尋帳號、姓名或電話" style="flex:1;min-width:0"
                        prop:value=move || query.get()
                        on:input=move |e| query.set(event_target_value(&e))
                        on:keydown=move |e: web_sys::KeyboardEvent| {
                            if e.key() == "Enter" { e.prevent_default(); load(); }
                        } />
                    <button class="btn btn-primary" style="white-space:nowrap;flex-shrink:0"
                        on:click=move |_| load()>"搜尋"</button>
                </div>
            </div>

            <div class="table-container">
                <table>
                    <thead><tr><th>"姓名"</th><th>"帳號"</th><th>"角色"</th><th>"電話"</th><th>"狀態"</th><th>"操作"</th></tr></thead>
                    <tbody>
                        {move || users.get().iter().map(|u| {
                            let id = u["id"].as_i64().unwrap_or(0);
                            let name = u["name"].as_str().unwrap_or("").to_string();
                            let account = u["account"].as_str().map(|s| s.to_string()).unwrap_or_else(|| "—".to_string());
                            let role = u["role"].as_str().unwrap_or("").to_string();
                            let role_label = match role.as_str() {
                                "Front Desk" => "前台".to_string(),
                                "Groomer"    => "美容師".to_string(),
                                _ => role.clone(),
                            };
                            let phone = u["phone"].as_str().unwrap_or("-").to_string();
                            let status = u["accountStatus"].as_str().unwrap_or("").to_string();
                            let status_cl = status.clone();
                            let status_cls = match status.as_str() {
                                "啟用" => "badge badge-green",
                                "停用" => "badge badge-red",
                                _ => "badge badge-gray",  // 未啟用
                            };
                            let is_pending = status == "未啟用";
                            view! {
                                <tr>
                                    <td>{name}</td><td>{account}</td><td>{role_label}</td><td>{phone}</td>
                                    <td><span class=status_cls>{status.clone()}</span></td>
                                    <td>
                                        {if is_pending {
                                            view! { <span class="text-muted" style="font-size:0.8rem">"待首次登入"</span> }.into_any()
                                        } else {
                                            view! {
                                                <button class="btn btn-warning btn-sm"
                                                    on:click=move |_| do_toggle_status(id, status_cl.clone())>
                                                    {if status == "啟用" { "停用" } else { "啟用" }}
                                                </button>
                                            }.into_any()
                                        }}
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

fn urlencode(s: &str) -> String {
    js_sys::encode_uri_component(s).as_string().unwrap_or_else(|| s.to_string())
}

/// Feature: 管理服務項目
/// Rule: 管理員可新增服務項目（name, service_type, price, duration_min）
/// Rule: 管理員可修改服務項目資訊
/// Rule: 管理員可停用服務項目
/// Rule: 管理員可設定服務項目適用的寵物類型
#[component]
fn AdminServices() -> impl IntoView {
    let services: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let show_form = RwSignal::new(false);
    let svc_name = RwSignal::new(String::new());
    let svc_type = RwSignal::new("美容".to_string());
    let price = RwSignal::new(String::new());
    let duration = RwSignal::new(String::new());
    // pet_types checkboxes for create form
    let pt_cat = RwSignal::new(false);
    let pt_dog = RwSignal::new(false);
    let pt_hamster = RwSignal::new(false);
    let pt_guinea = RwSignal::new(false);
    let pt_rabbit = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());
    // For editing pet types of existing service
    let editing_pet_types_id: RwSignal<Option<i64>> = RwSignal::new(None);
    let ept_cat = RwSignal::new(false);
    let ept_dog = RwSignal::new(false);
    let ept_hamster = RwSignal::new(false);
    let ept_guinea = RwSignal::new(false);
    let ept_rabbit = RwSignal::new(false);

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/services").await {
                services.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_create = move |_| {
        let nm = svc_name.get();
        let p = price.get().parse::<i64>().unwrap_or(0);
        if nm.is_empty() || p <= 0 { error.set("請填寫名稱和價格".to_string()); return; }
        let mut pet_types: Vec<&'static str> = vec![];
        if pt_cat.get() { pet_types.push("貓"); }
        if pt_dog.get() { pet_types.push("狗"); }
        if pt_hamster.get() { pet_types.push("倉鼠"); }
        if pt_guinea.get() { pet_types.push("天竺鼠"); }
        if pt_rabbit.get() { pet_types.push("兔子"); }
        spawn_local(async move {
            let body = json!({
                "name": nm,
                "service_type": svc_type.get(),
                "price": p,
                "duration_min": duration.get().parse::<i32>().unwrap_or(60),
                "is_active": true,
                "pet_types": pet_types
            });
            match api::post::<_, Value>("/services", &body).await {
                Ok(_) => { msg.set("服務項目已建立".to_string()); show_form.set(false); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let do_deactivate = move |svc_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/services/{}/deactivate", svc_id), &body).await {
                Ok(_) => { msg.set("服務已停用".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let do_activate = move |svc_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/services/{}/activate", svc_id), &body).await {
                Ok(_) => { msg.set("服務已重新啟用".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let open_edit_pet_types = move |svc_id: i64, current: Vec<String>| {
        editing_pet_types_id.set(Some(svc_id));
        ept_cat.set(current.contains(&"貓".to_string()));
        ept_dog.set(current.contains(&"狗".to_string()));
        ept_hamster.set(current.contains(&"倉鼠".to_string()));
        ept_guinea.set(current.contains(&"天竺鼠".to_string()));
        ept_rabbit.set(current.contains(&"兔子".to_string()));
    };

    let do_save_pet_types = move |_| {
        let Some(svc_id) = editing_pet_types_id.get() else { return; };
        let mut pet_types: Vec<&'static str> = vec![];
        if ept_cat.get() { pet_types.push("貓"); }
        if ept_dog.get() { pet_types.push("狗"); }
        if ept_hamster.get() { pet_types.push("倉鼠"); }
        if ept_guinea.get() { pet_types.push("天竺鼠"); }
        if ept_rabbit.get() { pet_types.push("兔子"); }
        spawn_local(async move {
            let body = json!({ "pet_types": pet_types });
            match api::put::<_, Value>(&format!("/services/{}/pet-types", svc_id), &body).await {
                Ok(_) => {
                    msg.set("適用寵物類型已更新".to_string());
                    editing_pet_types_id.set(None);
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <div class="flex justify-between items-center mb-2">
                <h1 class="page-title" style="margin-bottom:0">"服務項目管理"</h1>
                <button class="btn btn-primary" on:click=move |_| show_form.update(|v| *v = !*v)>
                    {move || if show_form.get() { "取消" } else { "+ 新增服務" }}
                </button>
            </div>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if show_form.get() {
                view! {
                    <div class="card">
                        <div class="card-title">"新增服務項目"</div>
                        <div class="grid-2">
                            <div class="form-group"><label>"服務名稱 *"</label>
                                <input type="text" on:input=move |e| svc_name.set(event_target_value(&e)) /></div>
                            <div class="form-group"><label>"服務類型"</label>
                                <select on:change=move |e| svc_type.set(event_target_value(&e))>
                                    <option value="美容">"美容"</option>
                                    <option value="旅宿">"旅宿"</option>
                                    <option value="其他">"其他"</option>
                                </select>
                            </div>
                            <div class="form-group"><label>"價格 (元) *"</label>
                                <input type="number" on:input=move |e| price.set(event_target_value(&e)) /></div>
                            <div class="form-group"><label>"時長(分鐘) *"</label>
                                <input type="number" value="60" on:input=move |e| duration.set(event_target_value(&e)) /></div>
                        </div>
                        <div class="form-group"><label>"適用寵物類型"</label>
                            <div style="display:flex;gap:1rem;flex-wrap:wrap">
                                <label style="display:flex;align-items:center;gap:4px"><input type="checkbox" on:change=move |_| pt_cat.update(|v| *v = !*v) />"貓"</label>
                                <label style="display:flex;align-items:center;gap:4px"><input type="checkbox" on:change=move |_| pt_dog.update(|v| *v = !*v) />"狗"</label>
                                <label style="display:flex;align-items:center;gap:4px"><input type="checkbox" on:change=move |_| pt_hamster.update(|v| *v = !*v) />"倉鼠"</label>
                                <label style="display:flex;align-items:center;gap:4px"><input type="checkbox" on:change=move |_| pt_guinea.update(|v| *v = !*v) />"天竺鼠"</label>
                                <label style="display:flex;align-items:center;gap:4px"><input type="checkbox" on:change=move |_| pt_rabbit.update(|v| *v = !*v) />"兔子"</label>
                            </div>
                        </div>
                        <button class="btn btn-success" on:click=do_create>"建立"</button>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            // Pet types editing panel
            {move || if let Some(svc_id) = editing_pet_types_id.get() {
                view! {
                    <div class="card" style="border:2px solid #3b82f6">
                        <div class="card-title">{format!("設定適用寵物類型 (服務 #{})", svc_id)}</div>
                        <div style="display:flex;gap:1rem;flex-wrap:wrap;margin-bottom:1rem">
                            <label style="display:flex;align-items:center;gap:4px">
                                <input type="checkbox" checked=move || ept_cat.get()
                                    on:change=move |_| ept_cat.update(|v| *v = !*v) />"貓"</label>
                            <label style="display:flex;align-items:center;gap:4px">
                                <input type="checkbox" checked=move || ept_dog.get()
                                    on:change=move |_| ept_dog.update(|v| *v = !*v) />"狗"</label>
                            <label style="display:flex;align-items:center;gap:4px">
                                <input type="checkbox" checked=move || ept_hamster.get()
                                    on:change=move |_| ept_hamster.update(|v| *v = !*v) />"倉鼠"</label>
                            <label style="display:flex;align-items:center;gap:4px">
                                <input type="checkbox" checked=move || ept_guinea.get()
                                    on:change=move |_| ept_guinea.update(|v| *v = !*v) />"天竺鼠"</label>
                            <label style="display:flex;align-items:center;gap:4px">
                                <input type="checkbox" checked=move || ept_rabbit.get()
                                    on:change=move |_| ept_rabbit.update(|v| *v = !*v) />"兔子"</label>
                        </div>
                        <div style="display:flex;gap:0.5rem">
                            <button class="btn btn-success btn-sm" on:click=do_save_pet_types>"儲存"</button>
                            <button class="btn btn-sm" on:click=move |_| editing_pet_types_id.set(None)>"取消"</button>
                        </div>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            <div class="table-container">
                <table>
                    <thead><tr><th>"名稱"</th><th>"類型"</th><th>"價格"</th><th>"時長"</th><th>"適用寵物"</th><th>"狀態"</th><th>"操作"</th></tr></thead>
                    <tbody>
                        {move || services.get().iter().map(|s| {
                            let id = s["id"].as_i64().unwrap_or(0);
                            let name = s["name"].as_str().unwrap_or("").to_string();
                            let stype = s["serviceType"].as_str().unwrap_or("").to_string();
                            let price = s["price"].as_i64().unwrap_or(0);
                            let dur = s["durationMin"].as_i64().map(|d| format!("{}分", d)).unwrap_or("-".to_string());
                            let is_active = s["isActive"].as_bool().unwrap_or(true);
                            let pet_types: Vec<String> = s["petTypes"].as_array()
                                .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                                .unwrap_or_default();
                            let pt_display = if pet_types.is_empty() { "未設定".to_string() } else { pet_types.join("、") };
                            let pt_clone = pet_types.clone();
                            view! {
                                <tr>
                                    <td>{name}</td><td>{stype}</td>
                                    <td>{format!("${}", price)}</td><td>{dur}</td>
                                    <td>{pt_display}</td>
                                    <td><span class=if is_active { "badge badge-green" } else { "badge badge-gray" }>
                                        {if is_active { "啟用" } else { "停用" }}
                                    </span></td>
                                    <td>
                                        <button class="btn btn-sm" style="margin-right:4px"
                                            on:click=move |_| open_edit_pet_types(id, pt_clone.clone())>"設定寵物類型"</button>
                                        {if is_active {
                                            view! {
                                                <button class="btn btn-danger btn-sm" on:click=move |_| do_deactivate(id)>"停用"</button>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <button class="btn btn-success btn-sm" on:click=move |_| do_activate(id)>"啟用"</button>
                                            }.into_any()
                                        }}
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

/// Feature: 管理旅宿資源
/// 解析「{prefix}{trailing_int}」風格的房間名稱（如「貓房A-3」→ ("貓房A-", 3)）
fn parse_room_name(name: &str) -> Option<(String, i64)> {
    let chars: Vec<char> = name.chars().collect();
    let mut split = chars.len();
    for (i, c) in chars.iter().enumerate().rev() {
        if c.is_ascii_digit() { split = i; } else { break; }
    }
    if split == chars.len() { return None; }
    let prefix: String = chars[..split].iter().collect();
    let num: String = chars[split..].iter().collect();
    num.parse::<i64>().ok().map(|n| (prefix, n))
}

/// 在現有房間中找到該寵物類型最常見的前綴；回傳「下一個建議編號」
fn suggest_next_room(rooms: &[Value], pet_type: &str) -> Option<(String, i64)> {
    use std::collections::HashMap;
    let mut prefix_max: HashMap<String, i64> = HashMap::new();
    let mut prefix_count: HashMap<String, i64> = HashMap::new();
    for r in rooms {
        if r["petTypeScope"].as_str() != Some(pet_type) { continue; }
        // 含停用的也要納入，避免「停用」後別人再用舊編號
        let name = r["name"].as_str().unwrap_or("");
        if let Some((p, n)) = parse_room_name(name) {
            *prefix_count.entry(p.clone()).or_insert(0i64) += 1;
            let entry = prefix_max.entry(p).or_insert(0);
            if n > *entry { *entry = n; }
        }
    }
    // 選擇出現次數最多的前綴
    let best_prefix = prefix_count.into_iter().max_by_key(|(_, c)| *c).map(|(p, _)| p)?;
    let next = prefix_max.get(&best_prefix).copied().unwrap_or(0) + 1;
    Some((best_prefix, next))
}

/// Rule: 管理員可新增旅宿房間（name, pet_type_scope, capacity）
/// Rule: 管理介面可依 pet_type_scope 分組查看各類房間數量
/// Rule: 管理員可停用旅宿房間
#[component]
fn AdminRooms() -> impl IntoView {
    let rooms: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let stats: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let show_form = RwSignal::new(false);
    // "batch" = 同房型批次新增； "new" = 全新房型
    let form_mode = RwSignal::new("batch".to_string());
    let pet_type_scope = RwSignal::new("貓".to_string());
    let capacity = RwSignal::new("1".to_string());
    let env_notes = RwSignal::new(String::new());
    let batch_count = RwSignal::new("1".to_string());
    let name_prefix = RwSignal::new(String::new());
    let start_index = RwSignal::new(1i64);
    // 全新房型的單一名稱
    let room_name = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/rooms").await {
                rooms.set(v.as_array().cloned().unwrap_or_default());
            }
            if let Ok(v) = api::get::<Value>("/rooms/stats").await {
                stats.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    // 當寵物類型 / rooms 變動時，重新計算建議的下一個編號
    Effect::new(move |_| {
        let pt = pet_type_scope.get();
        let rs = rooms.get();
        if let Some((p, n)) = suggest_next_room(&rs, &pt) {
            name_prefix.set(p);
            start_index.set(n);
        } else {
            // 無同房型；給空值，讓使用者切到「全新房型」模式
            name_prefix.set(String::new());
            start_index.set(1);
        }
    });

    let do_create = move |_| {
        let cap = capacity.get().parse::<i32>().unwrap_or(0);
        if cap < 1 { error.set("容量須大於等於 1".to_string()); return; }
        let mode = form_mode.get();
        let pt = pet_type_scope.get();
        let env = env_notes.get();

        let body = if mode == "batch" {
            let pref = name_prefix.get();
            if pref.is_empty() {
                error.set("此寵物類型尚無現有房間可批次延伸，請改用「全新房型」".to_string()); return;
            }
            let cnt = batch_count.get().parse::<i32>().unwrap_or(1).max(1).min(50);
            json!({
                "name_prefix": pref,
                "start_index": start_index.get(),
                "count": cnt,
                "pet_type_scope": pt,
                "capacity": cap,
                "is_active": true,
                "env_notes": env,
            })
        } else {
            let nm = room_name.get();
            if nm.trim().is_empty() { error.set("請填寫房間名稱".to_string()); return; }
            json!({
                "name": nm,
                "pet_type_scope": pt,
                "capacity": cap,
                "is_active": true,
                "env_notes": env,
            })
        };

        spawn_local(async move {
            match api::post::<_, Value>("/rooms", &body).await {
                Ok(v) => {
                    let cnt = v["count"].as_i64().unwrap_or(1);
                    msg.set(format!("已建立 {} 間房間", cnt));
                    show_form.set(false);
                    room_name.set(String::new());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    let do_deactivate = move |room_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/rooms/{}/deactivate", room_id), &body).await {
                Ok(_) => { msg.set("房間已停用".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let do_activate = move |room_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/rooms/{}/activate", room_id), &body).await {
                Ok(_) => { msg.set("房間已重新啟用".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <div class="flex justify-between items-center mb-2">
                <h1 class="page-title" style="margin-bottom:0">"旅宿資源管理"</h1>
                <button class="btn btn-primary" on:click=move |_| show_form.update(|v| *v = !*v)>
                    {move || if show_form.get() { "取消" } else { "+ 新增房間" }}
                </button>
            </div>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            // Rule: 管理介面可依 pet_type_scope 分組查看各類房間數量
            <div class="stats-grid" style="margin-bottom:1rem">
                {move || stats.get().iter().map(|s| {
                    let scope = s["petTypeScope"].as_str().unwrap_or("").to_string();
                    let cnt = s["activeRoomCount"].as_i64().unwrap_or(0);
                    let cap = s["totalCapacity"].as_i64().unwrap_or(0);
                    view! {
                        <div class="stat-card">
                            <div class="stat-number">{cnt.to_string()}</div>
                            <div class="stat-label">{format!("{} 房間 (容量 {})", scope, cap)}</div>
                        </div>
                    }
                }).collect_view()}
            </div>

            {move || if show_form.get() {
                view! {
                    <div class="card">
                        <div class="card-title">"新增旅宿房間"</div>

                        <div class="form-group"><label>"建立模式"</label>
                            <div class="flex gap-1">
                                <label class="radio-pill">
                                    <input type="radio" name="room_mode" value="batch"
                                        prop:checked=move || form_mode.get() == "batch"
                                        on:change=move |_| form_mode.set("batch".to_string()) />
                                    " 同房型批次新增"
                                </label>
                                <label class="radio-pill">
                                    <input type="radio" name="room_mode" value="new"
                                        prop:checked=move || form_mode.get() == "new"
                                        on:change=move |_| form_mode.set("new".to_string()) />
                                    " 全新房型"
                                </label>
                            </div>
                        </div>

                        <div class="form-group"><label>"適用寵物類型 *"</label>
                            <select prop:value=move || pet_type_scope.get()
                                on:change=move |e| pet_type_scope.set(event_target_value(&e))>
                                <option value="貓">"貓"</option>
                                <option value="狗">"狗"</option>
                                <option value="倉鼠">"倉鼠"</option>
                                <option value="天竺鼠">"天竺鼠"</option>
                                <option value="兔子">"兔子"</option>
                            </select>
                        </div>

                        {move || if form_mode.get() == "batch" {
                            let prefix_now = name_prefix.get();
                            let start_now = start_index.get();
                            let count_now = batch_count.get().parse::<i64>().unwrap_or(1).max(1).min(50);
                            let end_now = start_now + count_now - 1;
                            view! {
                                <div>
                                    {if prefix_now.is_empty() {
                                        view! {
                                            <div class="alert alert-info">
                                                "此寵物類型尚無現有房間可延伸編號，請切換到「全新房型」模式建立第一間。"
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="alert alert-info">
                                                {format!("將建立 {} 間：{}{} ~ {}{}（沿用最常見的編號前綴）",
                                                    count_now, prefix_now, start_now, prefix_now, end_now)}
                                            </div>
                                        }.into_any()
                                    }}
                                    <div class="grid-2">
                                        <div class="form-group"><label>"建立數量 *"</label>
                                            <input type="number" min="1" max="50"
                                                prop:value=move || batch_count.get()
                                                on:input=move |e| batch_count.set(event_target_value(&e)) /></div>
                                        <div class="form-group"><label>"每間容量 (隻) *"</label>
                                            <input type="number" min="1"
                                                prop:value=move || capacity.get()
                                                on:input=move |e| capacity.set(event_target_value(&e)) /></div>
                                        <div class="form-group" style="grid-column:1/-1"><label>"環境說明（套用至所有新建房間）"</label>
                                            <input type="text" placeholder="如：溫度 20-26°C"
                                                prop:value=move || env_notes.get()
                                                on:input=move |e| env_notes.set(event_target_value(&e)) /></div>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="grid-2">
                                    <div class="form-group"><label>"房間名稱 *"</label>
                                        <input type="text" placeholder="如：貓房A-1"
                                            prop:value=move || room_name.get()
                                            on:input=move |e| room_name.set(event_target_value(&e)) /></div>
                                    <div class="form-group"><label>"容量 (隻) *"</label>
                                        <input type="number" min="1"
                                            prop:value=move || capacity.get()
                                            on:input=move |e| capacity.set(event_target_value(&e)) /></div>
                                    <div class="form-group" style="grid-column:1/-1"><label>"環境說明"</label>
                                        <input type="text" placeholder="如：溫度 20-26°C"
                                            prop:value=move || env_notes.get()
                                            on:input=move |e| env_notes.set(event_target_value(&e)) /></div>
                                </div>
                            }.into_any()
                        }}

                        <button class="btn btn-success" on:click=do_create>"建立房間"</button>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            <div class="table-container">
                <table>
                    <thead><tr><th>"名稱"</th><th>"適用寵物"</th><th>"容量"</th><th>"環境說明"</th><th>"狀態"</th><th>"操作"</th></tr></thead>
                    <tbody>
                        {move || rooms.get().iter().map(|r| {
                            let id = r["id"].as_i64().unwrap_or(0);
                            let name = r["name"].as_str().unwrap_or("").to_string();
                            let scope = r["petTypeScope"].as_str().unwrap_or("").to_string();
                            let cap = r["capacity"].as_i64().unwrap_or(1);
                            let env = r["envNotes"].as_str().unwrap_or("-").to_string();
                            let is_active = r["isActive"].as_bool().unwrap_or(true);
                            view! {
                                <tr>
                                    <td>{name}</td><td>{scope}</td>
                                    <td>{cap}</td><td>{env}</td>
                                    <td><span class=if is_active { "badge badge-green" } else { "badge badge-gray" }>
                                        {if is_active { "可用" } else { "停用" }}
                                    </span></td>
                                    <td>{if is_active {
                                        view! { <button class="btn btn-danger btn-sm" on:click=move |_| do_deactivate(id)>"停用"</button> }.into_any()
                                    } else {
                                        view! { <button class="btn btn-success btn-sm" on:click=move |_| do_activate(id)>"啟用"</button> }.into_any()
                                    }}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[component]
fn AdminGroomers() -> impl IntoView {
    let groomers: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let all_services: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_groomer = RwSignal::new(0i64);
    let groomer_services: RwSignal<Vec<i64>> = RwSignal::new(vec![]);
    let groomer_slots: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let msg = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());

    let load_groomers = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/groomers").await {
                // Rule: 停用美容師不出現在排程管理介面，避免被選為新預約資源
                let arr: Vec<Value> = v.as_array().cloned().unwrap_or_default()
                    .into_iter()
                    .filter(|g| g["accountStatus"].as_str() != Some("停用"))
                    .collect();
                groomers.set(arr);
            }
            if let Ok(v) = api::get::<Value>("/services").await {
                all_services.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load_groomers();

    let select_groomer = move |id: i64| {
        selected_groomer.set(id);
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/groomers/{}/services", id)).await {
                let ids: Vec<i64> = v.as_array().cloned().unwrap_or_default()
                    .iter().map(|s| s["serviceId"].as_i64().unwrap_or(0)).collect();
                groomer_services.set(ids);
            }
            if let Ok(v) = api::get::<Value>(&format!("/groomers/{}/schedule", id)).await {
                // 每天統整成單一區間：若 DB 同一 weekday 有多筆（例如 09-12 / 13-18），
                // 取最早 start 與最晚 end 合併（午休由系統自動排除，不需建模）
                let raw = v["slots"].as_array().cloned().unwrap_or_default();
                use std::collections::BTreeMap;
                let mut merged: BTreeMap<i64, (String, String)> = BTreeMap::new();
                for s in raw {
                    let wd = s["weekday"].as_i64().unwrap_or(0);
                    let start = s["slotStart"].as_str().unwrap_or("09:00").to_string();
                    let end   = s["slotEnd"].as_str().unwrap_or("18:00").to_string();
                    let start_hm = if start.len() >= 5 { start[..5].to_string() } else { start };
                    let end_hm   = if end.len()   >= 5 { end[..5].to_string()   } else { end   };
                    merged.entry(wd)
                        .and_modify(|(s0, e0)| {
                            if start_hm.as_str() < s0.as_str() { *s0 = start_hm.clone(); }
                            if end_hm.as_str()   > e0.as_str() { *e0 = end_hm.clone();   }
                        })
                        .or_insert((start_hm, end_hm));
                }
                let mut out: Vec<Value> = vec![];
                for (wd, (s0, e0)) in merged {
                    out.push(json!({ "weekday": wd, "slotStart": s0, "slotEnd": e0 }));
                }
                groomer_slots.set(out);
            }
        });
    };

    let do_save_services = move |_| {
        let gid = selected_groomer.get();
        let svc_ids = groomer_services.get();
        spawn_local(async move {
            let body = json!({ "service_ids": svc_ids });
            match api::put::<_, Value>(&format!("/groomers/{}/services", gid), &body).await {
                Ok(_) => msg.set("服務項目已更新".to_string()),
                Err(e) => error.set(e),
            }
        });
    };

    let do_save_slots = move |_| {
        let gid = selected_groomer.get();
        let current = groomer_slots.get();
        // 前端先檢查 weekday 重複
        let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
        for s in &current {
            let wd = s["weekday"].as_i64().unwrap_or(0);
            if !seen.insert(wd) {
                error.set(format!("「{}」重複設定了，每天只能有一個時段", weekday_label(wd)));
                return;
            }
        }
        let slots: Vec<Value> = current.iter().map(|s| {
            json!({
                "weekday": s["weekday"].as_i64().unwrap_or(1),
                "slot_start": s["slotStart"].as_str().unwrap_or("09:00"),
                "slot_end":   s["slotEnd"].as_str().unwrap_or("18:00"),
            })
        }).collect();
        spawn_local(async move {
            let body = json!({ "slots": slots });
            match api::put::<_, Value>(&format!("/groomers/{}/slots", gid), &body).await {
                Ok(_) => {
                    msg.set("可用時段已更新".to_string());
                    error.set(String::new());
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"美容師排程管理"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="grid-2">
                <div class="card">
                    <div class="card-title">"美容師列表"</div>
                    {move || groomers.get().iter().map(|g| {
                        let id = g["id"].as_i64().unwrap_or(0);
                        let name = g["name"].as_str().unwrap_or("").to_string();
                        let is_selected = selected_groomer.get() == id;
                        view! {
                            <div style=move || format!("padding:0.5rem;border-radius:4px;cursor:pointer;margin-bottom:0.25rem;background:{};",
                                if is_selected { "#bee3f8" } else { "#f7fafc" })
                                on:click=move |_| select_groomer(id)>
                                {name}
                            </div>
                        }
                    }).collect_view()}
                </div>

                {move || if selected_groomer.get() > 0 {
                    view! {
                        <div>
                            <div class="card">
                                <div class="card-title">"可承接服務"</div>
                                {move || all_services.get().iter().filter(|s| s["isActive"].as_bool().unwrap_or(true) && s["serviceType"].as_str() == Some("美容")).map(|s| {
                                    let id = s["id"].as_i64().unwrap_or(0);
                                    let name = s["name"].as_str().unwrap_or("").to_string();
                                    let checked = groomer_services.get().contains(&id);
                                    view! {
                                        <label style="display:flex;gap:0.5rem;align-items:center;padding:0.3rem 0">
                                            <input type="checkbox" checked=checked
                                                on:change=move |_| {
                                                    let mut sel = groomer_services.get();
                                                    if sel.contains(&id) { sel.retain(|&x| x != id); }
                                                    else { sel.push(id); }
                                                    groomer_services.set(sel);
                                                } />
                                            {name}
                                        </label>
                                    }
                                }).collect_view()}
                                <button class="btn btn-primary btn-sm mt-1" on:click=do_save_services>"儲存服務"</button>
                            </div>

                            <div class="card">
                                <div class="card-title">"可用時段"</div>
                                <div class="text-muted" style="font-size:0.8rem;margin-bottom:0.5rem">
                                    "每天只需設定「一個」工作區間（須在營業時間 09:00–18:00 內）。若區間跨越午休時間，系統在產生會員可預約時段時，會自動排除 12:00–13:00。"
                                </div>
                                {move || {
                                    let slots = groomer_slots.get();
                                    if slots.is_empty() {
                                        view! { <div class="text-muted" style="font-size:0.85rem;padding:0.25rem 0">"尚未設定時段，請點下方新增。"</div> }.into_any()
                                    } else {
                                        slots.into_iter().enumerate().map(|(idx, s)| {
                                            let wd = s["weekday"].as_i64().unwrap_or(1);
                                            let start = s["slotStart"].as_str().unwrap_or("09:00").to_string();
                                            let end   = s["slotEnd"].as_str().unwrap_or("18:00").to_string();
                                            let start_hm = if start.len() >= 5 { start[..5].to_string() } else { start.clone() };
                                            let end_hm   = if end.len()   >= 5 { end[..5].to_string()   } else { end.clone()   };
                                            view! {
                                                <div style="display:flex;gap:0.25rem;padding:0.3rem 0;align-items:center;flex-wrap:nowrap">
                                                    <select style="width:80px;flex-shrink:0"
                                                        on:change=move |e| {
                                                            let v = event_target_value(&e).parse::<i64>().unwrap_or(1);
                                                            let mut arr = groomer_slots.get();
                                                            if let Some(obj) = arr.get_mut(idx).and_then(|x| x.as_object_mut()) {
                                                                obj.insert("weekday".into(), json!(v));
                                                            }
                                                            groomer_slots.set(arr);
                                                        }>
                                                        {(1..=7).map(|w| view! {
                                                            <option value=w.to_string() selected=move || wd == w>
                                                                {weekday_label(w)}
                                                            </option>
                                                        }).collect_view()}
                                                    </select>
                                                    <input type="time" min="09:00" max="18:00" step="900"
                                                        style="flex:1;min-width:0"
                                                        prop:value=start_hm
                                                        on:change=move |e| {
                                                            let v = event_target_value(&e);
                                                            let mut arr = groomer_slots.get();
                                                            if let Some(obj) = arr.get_mut(idx).and_then(|x| x.as_object_mut()) {
                                                                obj.insert("slotStart".into(), json!(v));
                                                            }
                                                            groomer_slots.set(arr);
                                                        } />
                                                    <span style="flex-shrink:0">"–"</span>
                                                    <input type="time" min="09:00" max="18:00" step="900"
                                                        style="flex:1;min-width:0"
                                                        prop:value=end_hm
                                                        on:change=move |e| {
                                                            let v = event_target_value(&e);
                                                            let mut arr = groomer_slots.get();
                                                            if let Some(obj) = arr.get_mut(idx).and_then(|x| x.as_object_mut()) {
                                                                obj.insert("slotEnd".into(), json!(v));
                                                            }
                                                            groomer_slots.set(arr);
                                                        } />
                                                    <button class="btn btn-danger btn-sm"
                                                        style="white-space:nowrap;flex-shrink:0"
                                                        on:click=move |_| {
                                                            let mut arr = groomer_slots.get();
                                                            if idx < arr.len() { arr.remove(idx); }
                                                            groomer_slots.set(arr);
                                                        }>"刪除"</button>
                                                </div>
                                            }
                                        }).collect_view().into_any()
                                    }
                                }}
                                <div class="flex gap-1" style="margin-top:0.5rem">
                                    <button class="btn btn-secondary btn-sm"
                                        on:click=move |_| {
                                            let arr = groomer_slots.get();
                                            // 找一個尚未被使用的 weekday；都用過就 fallback 到 1
                                            let used: std::collections::HashSet<i64> = arr.iter()
                                                .filter_map(|s| s["weekday"].as_i64()).collect();
                                            let next_wd = (1..=7).find(|w| !used.contains(w)).unwrap_or(1);
                                            let mut new_arr = arr;
                                            new_arr.push(json!({
                                                "weekday": next_wd,
                                                "slotStart": "09:00",
                                                "slotEnd": "18:00",
                                            }));
                                            // 依 weekday 排序，UI 才整齊
                                            new_arr.sort_by_key(|s| s["weekday"].as_i64().unwrap_or(0));
                                            groomer_slots.set(new_arr);
                                        }>"+ 新增當日時段"</button>
                                    <button class="btn btn-primary btn-sm" on:click=do_save_slots>"儲存時段"</button>
                                </div>
                            </div>
                        </div>
                    }.into_any()
                } else { view! { <div class="text-muted">"請從左側選擇美容師"</div> }.into_any() }}
            </div>
        </div>
    }
}

#[component]
fn AdminAppointments() -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let filter = RwSignal::new(String::new());

    let load = move || {
        let f = filter.get();
        spawn_local(async move {
            let url = if f.is_empty() { "/appointments".to_string() } else { format!("/appointments?status={}", f) };
            if let Ok(v) = api::get::<Value>(&url).await {
                appointments.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    view! {
        <div>
            <h1 class="page-title">"所有預約"</h1>
            <div class="card">
                <select on:change=move |e| { filter.set(event_target_value(&e)); load(); }>
                    <option value="">"全部"</option>
                    <option value="待服務">"待服務"</option>
                    <option value="待客戶確認">"待客戶確認"</option>
                    <option value="進行中">"進行中"</option>
                    <option value="服務完成_待交付">"待交付"</option>
                    <option value="已完成">"已完成"</option>
                    <option value="已取消">"已取消"</option>
                </select>
            </div>
            <div class="table-container">
                <table>
                    <thead><tr><th>"編號"</th><th>"會員"</th><th>"寵物"</th><th>"類型"</th><th>"時間"</th><th>"狀態"</th><th>"金額"</th></tr></thead>
                    <tbody>
                        {move || appointments.get().iter().map(|a| {
                            let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                            let member = a["memberName"].as_str().unwrap_or("").to_string();
                            let pet = a["petName"].as_str().unwrap_or("").to_string();
                            let btype = a["bookingType"].as_str().unwrap_or("").to_string();
                            // 時間：美容用 serviceAt、旅宿用 checkInAt（兩種都是 epoch ms）
                            let svc = a["serviceAt"].as_i64();
                            let chk = a["checkInAt"].as_i64();
                            let time = match (svc, chk) {
                                (Some(t), _) if t > 0 => fmt_audit_ts(t),
                                (_, Some(t)) if t > 0 => fmt_audit_ts(t),
                                _ => "—".to_string(),
                            };
                            let status = a["status"].as_str().unwrap_or("").to_string();
                            // 金額：以 estimatedFee 顯示，沒有就 — ；已取消的維持顯示原預計費用
                            let total = a["estimatedFee"].as_i64()
                                .map(|f| format!("NT$ {}", f))
                                .unwrap_or_else(|| "—".to_string());
                            let cls = status_badge_class(&status);
                            view! {
                                <tr>
                                    <td>{no}</td><td>{member}</td><td>{pet}</td>
                                    <td>{btype}</td><td>{time}</td>
                                    <td><span class=cls>{status}</span></td>
                                    <td>{total}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[component]
fn AdminPayments() -> impl IntoView {
    let payments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);

    spawn_local(async move {
        if let Ok(v) = api::get::<Value>("/payments").await {
            payments.set(v.as_array().cloned().unwrap_or_default());
        }
    });

    view! {
        <div>
            <h1 class="page-title">"付款／退款紀錄"</h1>
            <div class="table-container">
                <table>
                    <thead><tr><th>"預約ID"</th><th>"金額"</th><th>"方式"</th><th>"類型"</th><th>"操作人"</th><th>"時間"</th></tr></thead>
                    <tbody>
                        {move || payments.get().iter().map(|p| {
                            let appt_id = p["appointmentId"].as_i64().map(|i| i.to_string())
                                .or_else(|| p["appointmentNo"].as_str().map(|s| s.to_string()))
                                .unwrap_or("-".to_string());
                            let amt = p["amount"].as_i64().unwrap_or(0);
                            let method_raw = p["method"].as_str()
                                .or_else(|| p["paymentMethod"].as_str())
                                .unwrap_or("").to_string();
                            let method = humanize_payment_method(&method_raw);
                            let ptype_raw = p["type"].as_str().unwrap_or("").to_string();
                            let ptype = humanize_payment_type(&ptype_raw);
                            let operator = p["operatorName"].as_str().unwrap_or("").to_string();
                            let paid_at = p["paidAt"].as_i64()
                                .or_else(|| p["createdAt"].as_i64())
                                .unwrap_or(0);
                            let paid_at_str = fmt_audit_ts(paid_at);
                            let type_cls = if ptype_raw == "refund" { "badge badge-orange" } else { "badge badge-green" };
                            view! {
                                <tr>
                                    <td>{appt_id}</td><td>{format!("${}", amt)}</td><td>{method}</td>
                                    <td><span class=type_cls>{ptype}</span></td><td>{operator}</td><td>{paid_at_str}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

// 把後端的英文 type 轉成中文
fn humanize_payment_type(t: &str) -> &'static str {
    match t {
        "payment" => "付款",
        "refund"  => "退款",
        _ => "—",
    }
}

fn weekday_label(w: i64) -> &'static str {
    match w { 1 => "週一", 2 => "週二", 3 => "週三", 4 => "週四", 5 => "週五", 6 => "週六", 7 => "週日", _ => "" }
}

// 把後端的 method 轉成直觀文字
fn humanize_payment_method(m: &str) -> String {
    if m.is_empty() { return "—".to_string(); }
    match m {
        "現金"   => "現金".to_string(),
        "信用卡" => "信用卡".to_string(),
        "轉帳"   => "轉帳".to_string(),
        "行動支付" => "行動支付".to_string(),
        other => other.to_string(),
    }
}

#[component]
fn AdminIncidents() -> impl IntoView {
    let incidents: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let msg = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/incidents").await {
                incidents.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_ack = move |id: i64| {
        spawn_local(async move {
            let body = json!({ "notes": "管理員已確認" });
            match api::put::<_, Value>(&format!("/incidents/{}/acknowledge", id), &body).await {
                Ok(_) => { msg.set("已確認".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"異常回報管理"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            <div class="table-container">
                <table>
                    <thead><tr><th>"預約"</th><th>"美容師"</th><th>"嚴重度"</th><th>"描述"</th><th>"狀態"</th><th>"操作"</th></tr></thead>
                    <tbody>
                        {move || incidents.get().iter().map(|inc| {
                            let id = inc["id"].as_i64().unwrap_or(0);
                            let no = inc["appointmentNo"].as_str().unwrap_or("").to_string();
                            let groomer = inc["groomerName"].as_str().unwrap_or("").to_string();
                            let sev = inc["severity"].as_str().unwrap_or("").to_string();
                            let desc = inc["content"].as_str()
                                .or_else(|| inc["description"].as_str()).unwrap_or("").to_string();
                            let status = inc["status"].as_str().unwrap_or("").to_string();
                            let sev_cls = match sev.as_str() { "嚴重" => "badge badge-red", "中度" => "badge badge-orange", _ => "badge badge-yellow" };
                            let is_unacked = status == "未確認";
                            view! {
                                <tr>
                                    <td>{no}</td><td>{groomer}</td>
                                    <td><span class=sev_cls>{sev}</span></td>
                                    <td>{desc}</td>
                                    <td><span class=if is_unacked { "badge badge-yellow" } else { "badge badge-green" }>{status}</span></td>
                                    <td>{if is_unacked {
                                        view! { <button class="btn btn-primary btn-sm" on:click=move |_| do_ack(id)>"確認"</button> }.into_any()
                                    } else { view! { <span>"-"</span> }.into_any() }}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

// 將後端 target_type 的英文欄位轉成中文，方便閱讀
fn humanize_target_type(t: &str) -> &'static str {
    match t {
        "appointments" => "預約",
        "appointment_service_items" => "預約服務項目",
        "payment_records" => "付款／退款紀錄",
        "users" => "使用者帳號",
        "service_records" => "服務紀錄",
        "incident_reports" => "異常回報",
        "pets" => "寵物資料",
        "reviews" => "評價",
        "consultations" => "諮詢",
        "services" => "服務項目",
        "lodging_rooms" => "旅宿房間",
        "groomer_services" => "美容師可承接服務",
        "groomer_slots" => "美容師可用時段",
        _ => "其他",
    }
}

// 範疇依「操作者角色」分類：
//   internal = 內部員工執行的代客操作（管理員 / 前台 / 美容師）
//              例：櫃檯代客預約、代客付款／退款、解鎖帳號可重設密碼、停用員工等
//   customer = 顧客本人自行操作（會員）
//              例：自助預約、自助取消、修改預約、重設密碼等
fn audit_scope_of(role: &str) -> &'static str {
    match role {
        "Administrator" | "Front Desk" | "Groomer" => "internal",
        "Member" => "customer",
        _ => "other",
    }
}

fn scope_label(s: &str) -> &'static str {
    match s {
        "internal" => "內部人員操作",
        "customer" => "顧客自行操作",
        _          => "其他",
    }
}

fn scope_badge(s: &str) -> &'static str {
    match s {
        "internal" => "badge badge-blue",
        "customer" => "badge badge-orange",
        _          => "badge badge-gray",
    }
}

// 把員工角色翻成中文，用在「操作者」欄位後綴
fn operator_role_label(role: &str) -> &'static str {
    match role {
        "Administrator" => "管理員",
        "Front Desk"    => "前台",
        "Groomer"       => "美容師",
        "Member"        => "會員",
        _ => "",
    }
}

fn fmt_audit_ts(ms: i64) -> String {
    if ms <= 0 { return "—".to_string(); }
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        d.get_full_year(), d.get_month()+1, d.get_date(),
        d.get_hours(), d.get_minutes(), d.get_seconds())
}

// 業務領域 → 對應 target_type 集合（用逗號分隔送給後端的 target_types）
fn audit_category_targets(scope: &str, key: &str) -> &'static str {
    match (scope, key) {
        // 內部人員操作
        ("internal", "appointments")     => "appointments,appointment_service_items",
        ("internal", "payments")         => "payment_records",
        ("internal", "service_logs")     => "service_records,incident_reports",
        ("internal", "manage_services")  => "services,lodging_rooms,groomer_services,groomer_slots",
        ("internal", "member_setup")     => "users",
        // FR-AD-07: 資源異動本身
        ("internal", "resource_closure") => "resource_closure",
        // FR-AD-07-A: 客戶確認流程（透過 action_types 精準過濾，target_type 仍是 appointments）
        ("internal", "pending_confirm")  => "appointments",
        // 顧客自行操作
        ("customer", "appointments")     => "appointments,appointment_service_items",
        ("customer", "payments")         => "payment_records",
        ("customer", "password_reset")   => "users",
        ("customer", "pending_confirm")  => "appointments",
        _ => "",
    }
}

// FR-AD-07-A: 客戶確認流程需用 action_type 進一步過濾（避免跟一般「修改預約」「取消預約」混在一起）
fn audit_category_actions(scope: &str, key: &str) -> &'static str {
    match (scope, key) {
        ("internal", "resource_closure") => "建立資源異動,解除資源異動,修改資源異動",
        ("internal", "pending_confirm")  => "自動改派,客戶接受改派,客戶取消改派,自動接受改派",
        ("customer", "pending_confirm")  => "客戶接受改派,客戶取消改派",
        _ => "",
    }
}

#[component]
fn AdminAuditLogs() -> impl IntoView {
    let logs: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let filter_category = RwSignal::new(String::new()); // 業務領域 key
    let filter_scope    = RwSignal::new(String::new()); // "" / "internal" / "customer"

    let load = move || {
        let cat   = filter_category.get();
        let scope = filter_scope.get();
        spawn_local(async move {
            let mut params: Vec<String> = vec![];
            if !scope.is_empty() {
                params.push(format!("scope={}", scope));
                let targets = audit_category_targets(&scope, &cat);
                if !targets.is_empty() {
                    params.push(format!("target_types={}", targets));
                }
                // FR-AD-07-A: 某些分類需要進一步以 action_types 精準過濾
                let actions = audit_category_actions(&scope, &cat);
                if !actions.is_empty() {
                    params.push(format!("action_types={}", js_sys::encode_uri_component(actions).as_string().unwrap_or_else(|| actions.to_string())));
                }
            }
            let url = if params.is_empty() {
                "/audit-logs".to_string()
            } else {
                format!("/audit-logs?{}", params.join("&"))
            };
            if let Ok(v) = api::get::<Value>(&url).await {
                logs.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    view! {
        <div>
            <h1 class="page-title">"稽核日誌"</h1>
            <div class="card">
                <div style="display:flex;gap:0.25rem;align-items:center;flex-wrap:wrap">
                    <select
                        on:change=move |e| {
                            filter_scope.set(event_target_value(&e));
                            // 切換範疇時清空動作分類，避免殘留不適用的選項
                            filter_category.set(String::new());
                            load();
                        }>
                        <option value="" selected=move || filter_scope.get().is_empty()>"全部操作者"</option>
                        <option value="internal" selected=move || filter_scope.get() == "internal">"內部人員操作"</option>
                        <option value="customer" selected=move || filter_scope.get() == "customer">"顧客自行操作"</option>
                    </select>
                    {move || {
                        let scope = filter_scope.get();
                        let cur = filter_category.get();
                        // 依範疇動態切換可選的「動作分類」
                        match scope.as_str() {
                            "internal" => view! {
                                <select on:change=move |e| { filter_category.set(event_target_value(&e)); load(); }>
                                    <option value="" selected=move || cur.is_empty()>"全部動作分類"</option>
                                    <option value="appointments"     selected=move || filter_category.get() == "appointments">"預約相關（代客預約、修改、取消）"</option>
                                    <option value="payments"         selected=move || filter_category.get() == "payments">"付款／退款（代客付款、退款）"</option>
                                    <option value="service_logs"     selected=move || filter_category.get() == "service_logs">"服務相關（服務紀錄、異常回報）"</option>
                                    <option value="manage_services"  selected=move || filter_category.get() == "manage_services">"管理服務項目（服務項目、旅宿房間、美容師可承接項目／可用時段）"</option>
                                    <option value="member_setup"     selected=move || filter_category.get() == "member_setup">"會員設定相關（解鎖帳號、新建快速顧客、員工帳號管理）"</option>
                                    <option value="resource_closure" selected=move || filter_category.get() == "resource_closure">"資源異動（場館公休／房間維修／美容師請假）"</option>
                                    <option value="pending_confirm"  selected=move || filter_category.get() == "pending_confirm">"客戶確認流程（自動改派、接受／取消／自動接受）"</option>
                                </select>
                            }.into_any(),
                            "customer" => view! {
                                <select on:change=move |e| { filter_category.set(event_target_value(&e)); load(); }>
                                    <option value="" selected=move || cur.is_empty()>"全部動作分類"</option>
                                    <option value="appointments"    selected=move || filter_category.get() == "appointments">"預約相關（建立、修改、取消）"</option>
                                    <option value="payments"        selected=move || filter_category.get() == "payments">"付款／退款（自助退款等）"</option>
                                    <option value="password_reset"  selected=move || filter_category.get() == "password_reset">"重設密碼"</option>
                                    <option value="pending_confirm" selected=move || filter_category.get() == "pending_confirm">"客戶確認（接受改派／取消改派）"</option>
                                </select>
                            }.into_any(),
                            // 未選範疇時隱藏細項選單（避免混淆）
                            _ => view! { <span class="text-muted" style="font-size:0.8rem">"（請先選擇操作者範疇，以查看對應動作分類）"</span> }.into_any(),
                        }
                    }}
                </div>
            </div>
            <div class="table-container">
                <table>
                    <thead><tr><th>"操作者"</th><th>"動作"</th><th>"範疇"</th><th>"目標類型"</th><th>"目標 ID"</th><th>"時間"</th></tr></thead>
                    <tbody>
                        {move || logs.get().iter().map(|l| {
                            let operator = l["operatorName"].as_str().unwrap_or("").to_string();
                            let operator_role = l["operatorRole"].as_str().unwrap_or("").to_string();
                            let role_lbl = operator_role_label(&operator_role);
                            let action = l["actionType"].as_str().unwrap_or("").to_string();
                            let target_type = l["targetType"].as_str().unwrap_or("").to_string();
                            let target_id = l["targetId"].as_i64().unwrap_or(0);
                            let created_at = l["createdAt"].as_i64().unwrap_or(0);
                            let scope = audit_scope_of(&operator_role);
                            let operator_text = if role_lbl.is_empty() {
                                operator.clone()
                            } else {
                                format!("{}（{}）", operator, role_lbl)
                            };
                            view! {
                                <tr>
                                    <td>{operator_text}</td>
                                    <td>{action}</td>
                                    <td><span class=scope_badge(scope)>{scope_label(scope)}</span></td>
                                    <td>{humanize_target_type(&target_type)}</td>
                                    <td>{target_id.to_string()}</td>
                                    <td>{fmt_audit_ts(created_at)}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[component]
fn AdminUserSearch() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let results: RwSignal<Vec<Value>> = RwSignal::new(vec![]);

    let do_search = move |_| {
        let q = query.get();
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/users/search?q={}", q)).await {
                results.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"顧客查詢"</h1>
            <div class="card">
                <div class="flex gap-1">
                    <input type="text" placeholder="輸入姓名、帳號或電話" style="flex:1"
                        on:input=move |e| query.set(event_target_value(&e))
                        on:keydown=move |e: web_sys::KeyboardEvent| {
                            if e.key() == "Enter" {
                                e.prevent_default();
                                let q = query.get();
                                spawn_local(async move {
                                    if let Ok(v) = api::get::<Value>(&format!("/users/search?q={}", q)).await {
                                        results.set(v.as_array().cloned().unwrap_or_default());
                                    }
                                });
                            }
                        } />
                    <button class="btn btn-primary" on:click=do_search>"搜尋"</button>
                </div>
            </div>
            <div class="table-container">
                <table>
                    <thead><tr><th>"姓名"</th><th>"帳號"</th><th>"電話"</th><th>"角色"</th><th>"狀態"</th></tr></thead>
                    <tbody>
                        {move || results.get().iter().map(|u| {
                            let name = u["name"].as_str().unwrap_or("").to_string();
                            let account = u["account"].as_str().unwrap_or("").to_string();
                            let phone = u["phone"].as_str().unwrap_or("-").to_string();
                            let role = u["role"].as_str().unwrap_or("").to_string();
                            let status = u["accountStatus"].as_str().unwrap_or("").to_string();
                            let status2 = status.clone();
                            view! {
                                <tr>
                                    <td>{name}</td><td>{account}</td><td>{phone}</td><td>{role}</td>
                                    <td><span class=match status.as_str() { "啟用" => "badge badge-green", "停用" => "badge badge-red", _ => "badge badge-gray" }>{status2}</span></td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[component]
fn AdminNewCustomer() -> impl IntoView {
    let name = RwSignal::new(String::new());
    let account = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let do_create = move |_| {
        let nm = name.get();
        let acc = account.get();
        if nm.is_empty() || acc.is_empty() { error.set("姓名和帳號為必填".to_string()); return; }
        spawn_local(async move {
            let body = json!({ "name": nm, "account": acc, "phone": phone.get() });
            match api::post::<_, Value>("/users/new-customer", &body).await {
                Ok(_) => msg.set("客戶帳號建立成功".to_string()),
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"建立新客戶"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            <div class="card">
                <div class="form-group"><label>"姓名 *"</label>
                    <input type="text" on:input=move |e| name.set(event_target_value(&e)) /></div>
                <div class="form-group"><label>"帳號 *"</label>
                    <input type="text" on:input=move |e| account.set(event_target_value(&e)) /></div>
                <div class="form-group"><label>"電話"</label>
                    <input type="tel" on:input=move |e| phone.set(event_target_value(&e)) /></div>
                <button class="btn btn-success" on:click=do_create>"建立客戶帳號"</button>
            </div>
        </div>
    }
}

// ─── 分析報表 ──────────────────────────────────────────────────────────────

fn fmt_money(n: i64) -> String {
    let neg = n < 0;
    let s = n.abs().to_string();
    let bytes = s.as_bytes();
    let mut out = String::new();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 { out.push(','); }
        out.push(*b as char);
    }
    if neg { format!("-NT$ {}", out) } else { format!("NT$ {}", out) }
}

fn n(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(|x| x.as_i64()).unwrap_or(0)
}
fn nf(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(|x| x.as_f64()).unwrap_or(0.0)
}
fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

#[component]
fn AdminReports() -> impl IntoView {
    let period = RwSignal::new("month".to_string());
    let data: RwSignal<Option<Value>> = RwSignal::new(None);
    let loading = RwSignal::new(false);
    let error = RwSignal::new(String::new());

    let load = move || {
        loading.set(true);
        error.set(String::new());
        let p = period.get();
        spawn_local(async move {
            let path = format!("/reports/dashboard?period={}", p);
            match api::get::<Value>(&path).await {
                Ok(v) => data.set(Some(v)),
                Err(e) => error.set(e),
            }
            loading.set(false);
        });
    };
    load();

    let switch_period = move |p: &'static str| {
        period.set(p.to_string());
        load();
    };

    view! {
        <div>
            <h1 class="page-title">"分析報表"</h1>

            <div class="report-period-tabs">
                {move || {
                    let cur = period.get();
                    [("month","本月"),("quarter","本季"),("year","本年")].iter().map(|(p,label)| {
                        let active = cur == *p;
                        let p = *p;
                        let label = *label;
                        view! {
                            <button
                                class=format!("btn btn-sm {}", if active { "btn-primary" } else { "btn-secondary" })
                                on:click=move |_| switch_period(p)>
                                {label}
                            </button>
                        }
                    }).collect_view()
                }}
                {move || data.get().and_then(|d| {
                    d.get("range").and_then(|r| r.get("label")).and_then(|l| l.as_str()).map(|s| s.to_string())
                }).map(|label| view! {
                    <span class="report-period-label">{label}</span>
                })}
            </div>

            {move || if !error.get().is_empty() {
                view! { <div class="alert alert-error">{error.get()}</div> }.into_any()
            } else { view! { <span></span> }.into_any() }}

            {move || if loading.get() && data.get().is_none() {
                view! { <div class="loading">"載入中..."</div> }.into_any()
            } else if let Some(d) = data.get() {
                view! { <ReportContent d=d /> }.into_any()
            } else {
                view! { <span></span> }.into_any()
            }}
        </div>
    }
}

#[component]
fn ReportContent(d: Value) -> impl IntoView {
    let summary = d.get("summary").cloned().unwrap_or(Value::Null);
    let revenue_trend = d.get("revenueTrend").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let revenue_by_type = d.get("revenueByType").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let booking_ratio = d.get("bookingTypeRatio").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let status_ratio = d.get("statusRatio").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let top_services = d.get("topServices").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let top_groomers = d.get("topGroomers").and_then(|v| v.as_array()).cloned().unwrap_or_default();

    let revenue = n(&summary, "revenue");
    let payment_total = n(&summary, "paymentTotal");
    let refund_total = n(&summary, "refundTotal");
    let appts = n(&summary, "appointments");
    let completed = n(&summary, "completed");
    let cancelled = n(&summary, "cancelled");
    let cancel_rate = nf(&summary, "cancelRate");
    let avg_order = n(&summary, "avgOrder");

    let trend_max = revenue_trend.iter().map(|m| n(m, "revenue").max(0)).max().unwrap_or(0);

    view! {
        // ── 摘要 ────────────────────────────────────────────────
        <div class="stats-grid">
            <div class="stat-card">
                <div class="stat-number">{fmt_money(revenue)}</div>
                <div class="stat-label">"當期淨營收"</div>
                <div class="stat-sub">{format!("收入 {} / 退款 {}", fmt_money(payment_total), fmt_money(refund_total))}</div>
            </div>
            <div class="stat-card">
                <div class="stat-number">{appts}</div>
                <div class="stat-label">"預約總數"</div>
                <div class="stat-sub">{format!("完成 {} / 取消 {}", completed, cancelled)}</div>
            </div>
            <div class="stat-card">
                <div class="stat-number">{format!("{:.1}%", cancel_rate)}</div>
                <div class="stat-label">"取消率"</div>
            </div>
            <div class="stat-card">
                <div class="stat-number">{fmt_money(avg_order)}</div>
                <div class="stat-label">"平均客單價"</div>
                <div class="stat-sub">"期間內有付款的預約平均"</div>
            </div>
        </div>

        // ── 12 個月趨勢 ─────────────────────────────────────────
        <div class="card">
            <div class="card-title">"近 12 個月營收趨勢"</div>
            <div class="trend-chart">
                {revenue_trend.iter().map(|m| {
                    let month = s(m, "month");
                    let rev = n(m, "revenue");
                    let height_pct = if trend_max > 0 { (rev.max(0) * 100 / trend_max).max(2) } else { 2 };
                    let short_month = month.split('-').nth(1).unwrap_or(&month).to_string();
                    view! {
                        <div class="trend-bar-col" title=format!("{}: {}", month, fmt_money(rev))>
                            <div class="trend-bar-value">{fmt_money(rev)}</div>
                            <div class="trend-bar" style=format!("height: {}%;", height_pct)></div>
                            <div class="trend-bar-label">{short_month}"月"</div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>

        // ── 兩欄：營收細項 + 預約類型 ───────────────────────────
        <div class="report-2col">
            <div class="card">
                <div class="card-title">"當期營收（依預約類型）"</div>
                {if revenue_by_type.is_empty() {
                    view! { <div class="empty-hint">"本期間尚無付款記錄"</div> }.into_any()
                } else {
                    let total: i64 = revenue_by_type.iter().map(|m| n(m, "revenue").max(0)).sum();
                    view! {
                        <div class="ratio-list">
                            {revenue_by_type.iter().map(|m| {
                                let bt = s(m, "bookingType");
                                let rev = n(m, "revenue");
                                let pct = if total > 0 { rev.max(0) * 100 / total } else { 0 };
                                view! {
                                    <div class="ratio-row">
                                        <div class="ratio-label">{bt}</div>
                                        <div class="ratio-bar-wrap">
                                            <div class="ratio-bar" style=format!("width: {}%;", pct)></div>
                                        </div>
                                        <div class="ratio-value">{fmt_money(rev)}</div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </div>

            <div class="card">
                <div class="card-title">"預約類型比例"</div>
                {if booking_ratio.is_empty() {
                    view! { <div class="empty-hint">"本期間尚無預約"</div> }.into_any()
                } else {
                    view! { <RatioRows rows=booking_ratio /> }.into_any()
                }}
            </div>
        </div>

        // ── 狀態比例 ─────────────────────────────────────────────
        <div class="card">
            <div class="card-title">"預約狀態分佈"</div>
            {if status_ratio.is_empty() {
                view! { <div class="empty-hint">"本期間尚無預約"</div> }.into_any()
            } else {
                view! { <RatioRows rows=status_ratio /> }.into_any()
            }}
        </div>

        // ── 兩欄：熱門服務 + 熱門美容師 ─────────────────────────
        <div class="report-2col">
            <div class="card">
                <div class="card-title">"熱門服務項目 Top 10"</div>
                {if top_services.is_empty() {
                    view! { <div class="empty-hint">"本期間尚無服務記錄"</div> }.into_any()
                } else {
                    view! {
                        <div class="table-container">
                            <table>
                                <thead>
                                    <tr>
                                        <th>"#"</th>
                                        <th>"服務名稱"</th>
                                        <th>"類型"</th>
                                        <th>"次數"</th>
                                        <th>"營收"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {top_services.iter().enumerate().map(|(i, m)| {
                                        let name = s(m, "name");
                                        let stype = s(m, "serviceType");
                                        let cnt = n(m, "count");
                                        let rev = n(m, "revenue");
                                        view! {
                                            <tr>
                                                <td>{i + 1}</td>
                                                <td>{name}</td>
                                                <td><span class="role-badge">{stype}</span></td>
                                                <td>{cnt}</td>
                                                <td>{fmt_money(rev)}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </div>

            <div class="card">
                <div class="card-title">"熱門美容師 Top 10"</div>
                {if top_groomers.is_empty() {
                    view! { <div class="empty-hint">"本期間尚無美容師工作記錄"</div> }.into_any()
                } else {
                    view! {
                        <div class="table-container">
                            <table>
                                <thead>
                                    <tr>
                                        <th>"#"</th>
                                        <th>"美容師"</th>
                                        <th>"接案數"</th>
                                        <th>"完成數"</th>
                                        <th>"平均評分"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {top_groomers.iter().enumerate().map(|(i, m)| {
                                        let name = s(m, "name");
                                        let cnt = n(m, "count");
                                        let done = n(m, "completed");
                                        let rating = m.get("avgRating").and_then(|v| v.as_f64());
                                        view! {
                                            <tr>
                                                <td>{i + 1}</td>
                                                <td>{name}</td>
                                                <td>{cnt}</td>
                                                <td>{done}</td>
                                                <td>{rating.map(|r| format!("★ {:.2}", r)).unwrap_or_else(|| "—".to_string())}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </div>
        </div>
    }
}

// ════════════════════════════════════════════════════════════════════════
// Feature: FR-AD-07 服務資源規則臨時異動（場館公休 / 房間維修 / 美容師請假）
// ════════════════════════════════════════════════════════════════════════
#[component]
fn AdminClosures() -> impl IntoView {
    let list: RwSignal<Vec<Value>> = RwSignal::new(Vec::new());
    let rooms: RwSignal<Vec<Value>> = RwSignal::new(Vec::new());
    let groomers: RwSignal<Vec<Value>> = RwSignal::new(Vec::new());
    let include_cancelled = RwSignal::new(false);
    let show_form = RwSignal::new(false);
    // 試算預覽結果（dry_run 回傳）
    let preview: RwSignal<Option<Value>> = RwSignal::new(None);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let closure_type = RwSignal::new("場館公休".to_string());
    let target_id = RwSignal::new(String::new());
    let start_date = RwSignal::new(String::new());
    let end_date = RwSignal::new(String::new());
    let start_preset = RwSignal::new("full".to_string());
    let end_preset = RwSignal::new("full".to_string());
    let start_custom_time = RwSignal::new("09:00".to_string());
    let end_custom_time = RwSignal::new("18:00".to_string());
    let reason = RwSignal::new(String::new());

    let today_str = today_yyyy_mm_dd();

    let load = move || {
        spawn_local(async move {
            let q = if include_cancelled.get_untracked() { "?include_cancelled=true" } else { "" };
            if let Ok(v) = api::get::<Value>(&format!("/closures{}", q)).await {
                list.set(v.as_array().cloned().unwrap_or_default());
            }
            if let Ok(v) = api::get::<Value>("/rooms").await {
                rooms.set(v.as_array().cloned().unwrap_or_default());
            }
            if let Ok(v) = api::get::<Value>("/groomers").await {
                groomers.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    // 共用：把表單轉成 request body（含驗證），驗證失敗時設 error 並回傳 None
    let build_body = move || -> Option<Value> {
        error.set(String::new());
        let ct = closure_type.get();
        let target_kind = match ct.as_str() {
            "場館公休" => "all",
            "房間維修" => "lodging_room",
            "美容師請假" => "groomer",
            _ => "all",
        };
        let sd = start_date.get();
        let ed = end_date.get();
        if sd.is_empty() || ed.is_empty() {
            error.set("請選擇開始與結束日期".to_string()); return None;
        }
        // 1) 日期層：先擋過去日，再擋結束 < 開始
        if sd < today_yyyy_mm_dd() { error.set("不可選擇過去的日期".to_string()); return None; }
        if ed < sd { error.set("結束日期須不早於開始日期".to_string()); return None; }

        // 2) 時段層：先驗證自訂時段落在營業時間內（提早給出最具體的錯）
        let s_time = preset_to_start_time(&start_preset.get(), &start_custom_time.get());
        let e_time = preset_to_end_time(&end_preset.get(), &end_custom_time.get());
        if start_preset.get() == "custom" && !is_in_business_hours(&s_time) {
            error.set("自訂開始時間須在營業時間 09:00–18:00 內".to_string()); return None;
        }
        if end_preset.get() == "custom" && !is_in_business_hours(&e_time) {
            error.set("自訂結束時間須在營業時間 09:00–18:00 內".to_string()); return None;
        }

        // 3) 同一天時，比較時段先後（給比「結束時間須晚於開始時間」更具體的訊息）
        if sd == ed {
            let s_min = hhmm_to_minutes(&s_time);
            let e_min = hhmm_to_minutes(&e_time);
            match (s_min, e_min) {
                (Some(s), Some(e)) if e <= s => {
                    error.set("同一天的結束時段須晚於開始時段".to_string()); return None;
                }
                _ => {}
            }
        }

        // 4) 最後做時間戳兜底（理論上前面已涵蓋，留作 defense-in-depth）
        let s_ms = parse_local_dt_to_ms(&format!("{}T{}", sd, s_time));
        let e_ms = parse_local_dt_to_ms(&format!("{}T{}", ed, e_time));
        if s_ms.is_none() || e_ms.is_none() { error.set("時間格式錯誤".to_string()); return None; }
        let s_ms = s_ms.unwrap();
        let e_ms = e_ms.unwrap();
        if e_ms <= s_ms { error.set("結束時間須晚於開始時間".to_string()); return None; }

        let mut body = json!({
            "closure_type": ct,
            "target_kind": target_kind,
            "start_at": s_ms,
            "end_at": e_ms,
            "reason": reason.get(),
        });
        if target_kind != "all" {
            let tid = target_id.get().parse::<i64>().ok();
            if tid.is_none() { error.set("請選擇對應的目標".to_string()); return None; }
            body["target_id"] = json!(tid.unwrap());
        }
        Some(body)
    };

    // 第一步：試算預覽（dry_run=true）
    let do_preview = move |_| {
        preview.set(None);
        let Some(mut body) = build_body() else { return; };
        body["dry_run"] = json!(true);
        spawn_local(async move {
            match api::post::<_, Value>("/closures", &body).await {
                Ok(v) => preview.set(Some(v)),
                Err(e) => error.set(e),
            }
        });
    };

    // 第二步：確認建立（dry_run=false）— 自動改派 + 把衝突預約推到「待客戶確認」
    let do_confirm = move |_| {
        let Some(body) = build_body() else { return; };
        spawn_local(async move {
            match api::post::<_, Value>("/closures", &body).await {
                Ok(v) => {
                    let auto = v.get("autoReassigned").and_then(|x| x.as_i64()).unwrap_or(0);
                    let manual = v.get("needManual").and_then(|x| x.as_i64()).unwrap_or(0);
                    let total = v.get("conflictCount").and_then(|x| x.as_i64()).unwrap_or(0);
                    let summary = if total == 0 {
                        "資源異動已建立（無衝突預約）".to_string()
                    } else {
                        format!("資源異動已建立。共影響 {} 筆預約：{} 筆已自動改派、{} 筆需人工處理。所有受影響預約已推到「待客戶確認」。", total, auto, manual)
                    };
                    msg.set(summary);
                    show_form.set(false);
                    preview.set(None);
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    let do_cancel = move |id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/closures/{}/cancel", id), &body).await {
                Ok(_) => { msg.set("異動已解除".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <div class="flex justify-between items-center mb-2">
                <h1 class="page-title" style="margin-bottom:0">"資源異動 / 公休"</h1>
                <button class="btn btn-primary" on:click=move |_| show_form.update(|v| *v = !*v)>
                    {move || if show_form.get() { "取消" } else { "+ 新增異動" }}
                </button>
            </div>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if show_form.get() {
                view! {
                    <div class="card">
                        <div class="card-title">"新增資源異動"</div>
                        <div class="form-group"><label>"異動類型"</label>
                            <select class="input"
                                prop:value=move || closure_type.get()
                                on:change=move |ev| {
                                    let new_type = event_target_value(&ev);
                                    closure_type.set(new_type.clone());
                                    target_id.set(String::new());
                                    // 切到非「美容師請假」時，把 custom preset 拉回 full
                                    if new_type != "美容師請假" {
                                        if start_preset.get_untracked() == "custom" { start_preset.set("full".to_string()); }
                                        if end_preset.get_untracked() == "custom" { end_preset.set("full".to_string()); }
                                    }
                                }>
                                <option value="場館公休">"場館公休（整館）"</option>
                                <option value="房間維修">"房間維修（指定房間）"</option>
                                <option value="美容師請假">"美容師請假（指定美容師）"</option>
                            </select>
                        </div>

                        {move || if closure_type.get() == "房間維修" {
                            let opts = rooms.get();
                            view! {
                                <div class="form-group"><label>"目標房間"</label>
                                    <select class="input"
                                        prop:value=move || target_id.get()
                                        on:change=move |ev| target_id.set(event_target_value(&ev))>
                                        <option value="">"-- 請選擇 --"</option>
                                        {opts.into_iter().map(|r| {
                                            let id = n(&r, "id").to_string();
                                            let nm = s(&r, "name");
                                            let scope = s(&r, "petTypeScope");
                                            view! { <option value={id.clone()}>{format!("{} ({})", nm, scope)}</option> }
                                        }).collect_view()}
                                    </select>
                                </div>
                            }.into_any()
                        } else if closure_type.get() == "美容師請假" {
                            let opts = groomers.get();
                            view! {
                                <div class="form-group"><label>"目標美容師"</label>
                                    <select class="input"
                                        prop:value=move || target_id.get()
                                        on:change=move |ev| target_id.set(event_target_value(&ev))>
                                        <option value="">"-- 請選擇 --"</option>
                                        {opts.into_iter().map(|g| {
                                            let id = n(&g, "id").to_string();
                                            let nm = s(&g, "name");
                                            view! { <option value={id.clone()}>{nm}</option> }
                                        }).collect_view()}
                                    </select>
                                </div>
                            }.into_any()
                        } else {
                            view! { <span></span> }.into_any()
                        }}

                        <div class="form-group">
                            <label>"開始日期"</label>
                            <input type="date" class="input"
                                min=today_str.clone()
                                prop:value=move || start_date.get()
                                on:mousedown=move |ev| { try_show_picker(&ev); }
                                on:input=move |ev| {
                                    let new_start = event_target_value(&ev);
                                    start_date.set(new_start.clone());
                                    // 若結束日期早於新開始日期，自動推到開始日期
                                    if !end_date.get_untracked().is_empty() && end_date.get_untracked() < new_start {
                                        end_date.set(new_start.clone());
                                    }
                                    // 變成「同一天」時，若結束自訂時刻早於開始自訂時刻，往後推到開始時刻。
                                    if end_preset.get_untracked() == "custom"
                                        && end_date.get_untracked() == new_start
                                        && !new_start.is_empty()
                                    {
                                        let start_t = preset_to_start_time(
                                            &start_preset.get_untracked(),
                                            &start_custom_time.get_untracked());
                                        let s_min = hhmm_to_minutes(&start_t).unwrap_or(0);
                                        let e_min = hhmm_to_minutes(&end_custom_time.get_untracked()).unwrap_or(0);
                                        if e_min <= s_min { end_custom_time.set(start_t); }
                                    }
                                } />
                            <div style="margin-top:0.5rem">
                                <label style="font-size:0.85rem;color:var(--text-muted)">"開始時段（營業時間 09:00–18:00）"</label>
                                <select class="input"
                                    prop:value=move || start_preset.get()
                                    on:change=move |ev| {
                                        let new_sp = event_target_value(&ev);
                                        start_preset.set(new_sp.clone());
                                        // 「整日」=當天 09:00–18:00：自動把結束日期同步成開始日期、結束時段設成 full。
                                        if new_sp == "full" && !start_date.get_untracked().is_empty() {
                                            end_date.set(start_date.get_untracked());
                                            end_preset.set("full".to_string());
                                        }
                                        // 同一天時，若結束 preset 已不合理，自動推到 "full"
                                        else if start_date.get_untracked() == end_date.get_untracked()
                                            && !start_date.get_untracked().is_empty()
                                            && is_end_preset_disabled(&end_preset.get_untracked(),
                                                &start_date.get_untracked(),
                                                &end_date.get_untracked(),
                                                &new_sp,
                                                &start_custom_time.get_untracked())
                                        {
                                            end_preset.set("full".to_string());
                                        }
                                    }>
                                    <option value="full">"整日（09:00 起）"</option>
                                    <option value="morning">"上午（09:00 起）"</option>
                                    <option value="afternoon">"下午（13:00 起）"</option>
                                    {move || if closure_type.get() == "美容師請假" {
                                        view! { <option value="custom">"自訂時間"</option> }.into_any()
                                    } else { view! { <span></span> }.into_any() }}
                                </select>
                                {move || if start_preset.get() == "custom" {
                                    // 將 "HH:MM" 字串以兩個 select（小時 09-18、分 00/15/30/45）呈現，
                                    // 確保任何瀏覽器/裝置都是 24 小時制、不會跳出 AM/PM 面板。
                                    let on_change_start = move |new_t: String| {
                                        let clamped = clamp_time_in_business(&new_t);
                                        start_custom_time.set(clamped.clone());
                                        if end_preset.get_untracked() == "custom"
                                            && !start_date.get_untracked().is_empty()
                                            && start_date.get_untracked() == end_date.get_untracked()
                                        {
                                            let s_min = hhmm_to_minutes(&clamped).unwrap_or(0);
                                            let e_min = hhmm_to_minutes(&end_custom_time.get_untracked()).unwrap_or(0);
                                            if e_min <= s_min { end_custom_time.set(clamped); }
                                        }
                                    };
                                    view! {
                                        <div style="display:flex;gap:0.4rem;align-items:center;margin-top:0.4rem">
                                            <select class="input" style="flex:1"
                                                prop:value=move || format!("{:02}", split_hhmm(&start_custom_time.get()).0)
                                                on:change={
                                                    let on_change_start = on_change_start.clone();
                                                    move |ev| {
                                                        let h = event_target_value(&ev);
                                                        let (_, mm) = split_hhmm(&start_custom_time.get_untracked());
                                                        on_change_start(format!("{}:{:02}", h, mm));
                                                    }
                                                }>
                                                {(9..=18).map(|h| view! {
                                                    <option value=format!("{:02}", h)>{format!("{:02}", h)}</option>
                                                }).collect_view()}
                                            </select>
                                            <span style="color:var(--text-muted)">":"</span>
                                            <select class="input" style="flex:1"
                                                prop:value=move || format!("{:02}", split_hhmm(&start_custom_time.get()).1)
                                                on:change={
                                                    let on_change_start = on_change_start.clone();
                                                    move |ev| {
                                                        let m = event_target_value(&ev);
                                                        let (hh, _) = split_hhmm(&start_custom_time.get_untracked());
                                                        on_change_start(format!("{:02}:{}", hh, m));
                                                    }
                                                }>
                                                {[0u32, 15, 30, 45].into_iter().map(|m| view! {
                                                    <option value=format!("{:02}", m)>{format!("{:02}", m)}</option>
                                                }).collect_view()}
                                            </select>
                                        </div>
                                        <div style="font-size:0.78rem;color:var(--text-muted);margin-top:0.2rem">
                                            "可填 09:00–18:00 內任意時刻；允許跨午休（例：10:00 開始）"
                                        </div>
                                    }.into_any()
                                } else { view! { <span></span> }.into_any() }}
                            </div>
                        </div>

                        <div class="form-group">
                            <label>"結束日期"</label>
                            // 結束日期 min 動態取「開始日期」或 today（取較晚者）
                            <input type="date" class="input"
                                min=move || {
                                    let sd = start_date.get();
                                    let t = today_yyyy_mm_dd();
                                    if sd > t { sd } else { t }
                                }
                                prop:value=move || end_date.get()
                                on:mousedown=move |ev| { try_show_picker(&ev); }
                                on:input=move |ev| {
                                    let new_end = event_target_value(&ev);
                                    end_date.set(new_end.clone());
                                    // 變成「同一天」時，把先前可能早於開始時刻的結束 custom time 自動修正。
                                    if end_preset.get_untracked() == "custom"
                                        && new_end == start_date.get_untracked()
                                        && !new_end.is_empty()
                                    {
                                        let start_t = preset_to_start_time(
                                            &start_preset.get_untracked(),
                                            &start_custom_time.get_untracked());
                                        let s_min = hhmm_to_minutes(&start_t).unwrap_or(0);
                                        let e_min = hhmm_to_minutes(&end_custom_time.get_untracked()).unwrap_or(0);
                                        if e_min <= s_min { end_custom_time.set(start_t); }
                                    }
                                } />
                            <div style="margin-top:0.5rem">
                                <label style="font-size:0.85rem;color:var(--text-muted)">"結束時段"</label>
                                <select class="input"
                                    prop:value=move || end_preset.get()
                                    on:change=move |ev| end_preset.set(event_target_value(&ev))>
                                    // 同一天時，結束 preset 須不早於開始 preset；不合理選項 disabled
                                    <option value="full" disabled=move || is_end_preset_disabled("full", &start_date.get(), &end_date.get(), &start_preset.get(), &start_custom_time.get())>"整日（18:00 止）"</option>
                                    <option value="morning" disabled=move || is_end_preset_disabled("morning", &start_date.get(), &end_date.get(), &start_preset.get(), &start_custom_time.get())>"上午（12:00 止）"</option>
                                    <option value="afternoon" disabled=move || is_end_preset_disabled("afternoon", &start_date.get(), &end_date.get(), &start_preset.get(), &start_custom_time.get())>"下午（18:00 止）"</option>
                                    {move || if closure_type.get() == "美容師請假" {
                                        view! { <option value="custom">"自訂時間"</option> }.into_any()
                                    } else { view! { <span></span> }.into_any() }}
                                </select>
                                {move || if end_preset.get() == "custom" {
                                    let same_day = start_date.get() == end_date.get() && !start_date.get().is_empty();
                                    let min_time = if same_day {
                                        preset_to_start_time(&start_preset.get(), &start_custom_time.get())
                                    } else {
                                        "09:00".to_string()
                                    };
                                    let (min_h, min_m) = split_hhmm(&min_time);
                                    let min_total = (min_h * 60 + min_m) as i32;
                                    let hint = if same_day {
                                        format!("不可早於開始時段 {}；最晚 18:00", min_time)
                                    } else {
                                        "可填 09:00–18:00 內任意時刻；允許跨午休".to_string()
                                    };
                                    let on_change_end = move |new_t: String| {
                                        let mut clamped = clamp_time_in_business(&new_t);
                                        if start_date.get_untracked() == end_date.get_untracked()
                                            && !start_date.get_untracked().is_empty()
                                        {
                                            let start_t = preset_to_start_time(
                                                &start_preset.get_untracked(),
                                                &start_custom_time.get_untracked());
                                            let s_min = hhmm_to_minutes(&start_t).unwrap_or(0);
                                            let e_min = hhmm_to_minutes(&clamped).unwrap_or(0);
                                            if e_min <= s_min { clamped = start_t; }
                                        }
                                        end_custom_time.set(clamped);
                                    };
                                    view! {
                                        <div style="display:flex;gap:0.4rem;align-items:center;margin-top:0.4rem">
                                            <select class="input" style="flex:1"
                                                prop:value=move || format!("{:02}", split_hhmm(&end_custom_time.get()).0)
                                                on:change={
                                                    let on_change_end = on_change_end.clone();
                                                    move |ev| {
                                                        let h = event_target_value(&ev);
                                                        let (_, mm) = split_hhmm(&end_custom_time.get_untracked());
                                                        on_change_end(format!("{}:{:02}", h, mm));
                                                    }
                                                }>
                                                {(9..=18).map(|h| {
                                                    // 同天時，小時 < 開始小時 → disabled。
                                                    let disabled = same_day && (h as i32) < min_h as i32;
                                                    view! {
                                                        <option value=format!("{:02}", h) disabled=disabled>{format!("{:02}", h)}</option>
                                                    }
                                                }).collect_view()}
                                            </select>
                                            <span style="color:var(--text-muted)">":"</span>
                                            <select class="input" style="flex:1"
                                                prop:value=move || format!("{:02}", split_hhmm(&end_custom_time.get()).1)
                                                on:change={
                                                    let on_change_end = on_change_end.clone();
                                                    move |ev| {
                                                        let m = event_target_value(&ev);
                                                        let (hh, _) = split_hhmm(&end_custom_time.get_untracked());
                                                        on_change_end(format!("{:02}:{}", hh, m));
                                                    }
                                                }>
                                                {[0u32, 15, 30, 45].into_iter().map(|m| {
                                                    // 同天時，當前小時等於開始小時時，分鐘必須 > 開始分鐘。
                                                    // 用 reactive closure 讓 disabled 隨著結束小時即時更新。
                                                    let disabled_fn = move || {
                                                        let cur_h = split_hhmm(&end_custom_time.get()).0 as i32;
                                                        let total = cur_h * 60 + m as i32;
                                                        same_day && total <= min_total
                                                    };
                                                    view! {
                                                        <option value=format!("{:02}", m) disabled=disabled_fn>{format!("{:02}", m)}</option>
                                                    }
                                                }).collect_view()}
                                            </select>
                                        </div>
                                        <div style="font-size:0.78rem;color:var(--text-muted);margin-top:0.2rem">
                                            {hint}
                                        </div>
                                    }.into_any()
                                } else { view! { <span></span> }.into_any() }}
                            </div>
                        </div>
                        <div class="form-group"><label>"原因 / 備註"</label>
                            <textarea class="input" rows="3"
                                prop:value=move || reason.get()
                                on:input=move |ev| reason.set(event_target_value(&ev)) />
                        </div>
                        <div class="alert alert-info" style="margin:0.5rem 0">
                            "送出後系統會先試算受影響的預約，並嘗試自動改派（房間維修 → 同房型其他房 / 美容師請假 → 其他可承接的美容師）；無論是否成功改派，受影響預約都會推到「待客戶確認」，由櫃檯通知客戶確認或取消。"
                        </div>
                        <button class="btn btn-primary" on:click=do_preview>"試算受影響預約"</button>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            // 試算預覽結果（建立前先試算，由管理員確認影響範圍）— 接在「新增資源異動」表單下方
            {move || if let Some(p) = preview.get() {
                let total = p.get("conflictCount").and_then(|x| x.as_i64()).unwrap_or(0);
                let auto = p.get("autoReassigned").and_then(|x| x.as_i64()).unwrap_or(0);
                let manual = p.get("needManual").and_then(|x| x.as_i64()).unwrap_or(0);
                let affected = p.get("affectedAppointments")
                    .and_then(|x| x.as_array()).cloned().unwrap_or_default();
                view! {
                    <div class="card" style="border-left:4px solid var(--caramel);">
                        <div class="card-title">"試算結果"</div>
                        <p>
                            {if total == 0 {
                                "此時段無任何衝突預約，可直接建立。".to_string()
                            } else {
                                format!("此異動將影響 {} 筆「待服務」預約：{} 筆可由系統自動改派、{} 筆無替代資源需櫃檯人工處理。所有受影響預約會被推到「待客戶確認」狀態。",
                                    total, auto, manual)
                            }}
                        </p>
                        {if !affected.is_empty() {
                            view! {
                                <table class="table">
                                    <thead><tr>
                                        <th>"預約編號"</th><th>"會員"</th><th>"電話"</th><th>"系統建議"</th>
                                    </tr></thead>
                                    <tbody>
                                        {affected.into_iter().map(|a| {
                                            let no = s(&a, "appointmentNo");
                                            let nm = s(&a, "memberName");
                                            let ph = s(&a, "memberPhone");
                                            let auto_all = a.get("autoReassigned").and_then(|x| x.as_bool()).unwrap_or(false);
                                            let partial = a.get("partialReassigned").and_then(|x| x.as_bool()).unwrap_or(false);
                                            let badge = if auto_all { ("status-active", "可自動改派") }
                                                        else if partial { ("status-pending", "部分改派") }
                                                        else { ("status-cancelled", "需人工處理") };
                                            view! {
                                                <tr>
                                                    <td>{no}</td>
                                                    <td>{nm}</td>
                                                    <td>{ph}</td>
                                                    <td><span class=format!("status-badge {}", badge.0)>{badge.1}</span></td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}
                        <div class="flex gap-1" style="margin-top:0.8rem">
                            <button class="btn btn-primary" on:click=do_confirm>"確認建立並執行"</button>
                            <button class="btn btn-outline" on:click=move |_| preview.set(None)>"返回修改"</button>
                        </div>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div class="flex justify-between items-center mb-1">
                    <div class="card-title" style="margin-bottom:0">"現有與歷史異動"</div>
                    <label class="checkbox-pill">
                        <input type="checkbox"
                            prop:checked=move || include_cancelled.get()
                            on:change=move |ev| {
                                use wasm_bindgen::JsCast;
                                let chk = ev.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap().checked();
                                include_cancelled.set(chk);
                                load();
                            } />
                        " 顯示已解除"
                    </label>
                </div>
                <table class="table">
                    <thead><tr>
                        <th>"類型"</th><th>"目標"</th><th>"起"</th><th>"訖"</th>
                        <th>"原因"</th><th>"建立者"</th><th>"狀態"</th><th>"操作"</th>
                    </tr></thead>
                    <tbody>
                        {move || list.get().iter().map(|c| {
                            let id = n(c, "id");
                            let ct = s(c, "closureType");
                            let tk = s(c, "targetKind");
                            let tid = c.get("targetId").and_then(|x| x.as_i64()).unwrap_or(0);
                            let target_label = match tk.as_str() {
                                "all" => "整館".to_string(),
                                "lodging_room" => rooms.get_untracked().iter().find(|r| n(r, "id") == tid)
                                    .map(|r| s(r, "name")).unwrap_or(format!("Room #{}", tid)),
                                "groomer" => groomers.get_untracked().iter().find(|g| n(g, "id") == tid)
                                    .map(|g| s(g, "name")).unwrap_or(format!("User #{}", tid)),
                                _ => "-".to_string(),
                            };
                            let s_ms = n(c, "startAt");
                            let e_ms = n(c, "endAt");
                            let cancelled = c.get("cancelledAt").map(|x| !x.is_null()).unwrap_or(false);
                            let status_label = if cancelled { "已解除" } else { "生效中" };
                            let status_class = if cancelled { "status-badge status-cancelled" } else { "status-badge status-active" };
                            view! {
                                <tr>
                                    <td>{ct}</td>
                                    <td>{target_label}</td>
                                    <td>{fmt_audit_ts(s_ms)}</td>
                                    <td>{fmt_audit_ts(e_ms)}</td>
                                    <td>{s(c, "reason")}</td>
                                    <td>{s(c, "createdByName")}</td>
                                    <td><span class=status_class>{status_label}</span></td>
                                    <td>
                                        {if !cancelled {
                                            view! {
                                                <button class="btn btn-sm btn-outline"
                                                    on:click=move |_| do_cancel(id)>"解除"</button>
                                            }.into_any()
                                        } else { view! { <span>"—"</span> }.into_any() }}
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

fn parse_local_dt_to_ms(s: &str) -> Option<i64> {
    // input format from <input type="datetime-local">: "YYYY-MM-DDTHH:MM"
    if s.is_empty() { return None; }
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(s));
    let ts = date.get_time();
    if ts.is_nan() { None } else { Some(ts as i64) }
}

fn today_yyyy_mm_dd() -> String {
    let d = js_sys::Date::new_0();
    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}

// 將 "HH:MM" 夾在營業時間 09:00–18:00 內；非法格式回退為 09:00。
fn clamp_time_in_business(t: &str) -> String {
    let m = match hhmm_to_minutes(t) { Some(v) => v, None => return "09:00".to_string() };
    let lo = 9 * 60;
    let hi = 18 * 60;
    let m = m.max(lo).min(hi);
    format!("{:02}:{:02}", m / 60, m % 60)
}

// 拆 "HH:MM" 為 (hour, minute) — 給 hour/minute select 用。
fn split_hhmm(t: &str) -> (u32, u32) {
    let parts: Vec<&str> = t.split(':').collect();
    let h = parts.get(0).and_then(|s| s.parse::<u32>().ok()).unwrap_or(9);
    let m = parts.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    (h, m)
}

// 起始時段預設：morning/afternoon/full → 該時段開始時刻
fn preset_to_start_time(preset: &str, custom: &str) -> String {
    match preset {
        "morning" | "full" => "09:00".to_string(),
        "afternoon" => "13:00".to_string(),
        "custom" => custom.to_string(),
        _ => "09:00".to_string(),
    }
}

// 結束時段預設：對應該時段結束時刻
fn preset_to_end_time(preset: &str, custom: &str) -> String {
    match preset {
        "morning" => "12:00".to_string(),
        "afternoon" | "full" => "18:00".to_string(),
        "custom" => custom.to_string(),
        _ => "18:00".to_string(),
    }
}

// 點擊 date / time input 時主動觸發 showPicker，桌面 Chrome / Edge 點任何位置都會彈出
fn try_show_picker(ev: &leptos::ev::MouseEvent) {
    use wasm_bindgen::JsCast;
    if let Some(target) = ev.target() {
        if let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() {
            // showPicker 是 JS API，呼叫前要 reflect-get；用 js_sys 反射呼叫避免 wasm-bindgen 缺定義時編譯失敗
            let _ = js_sys::Reflect::get(&input, &wasm_bindgen::JsValue::from_str("showPicker"))
                .ok()
                .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                .map(|f| f.call0(&input));
        }
    }
}

// 同一天時，根據開始時段判斷結束 preset 是否該 disabled
//  - 不是同一天：全 enabled
//  - 開始整日（09:00 起）：結束 morning(12:00 止) 不合理（區間 09:00–12:00 就足夠用 morning preset 表達）
//    → 但 morning preset 是「09:00–12:00」、afternoon 是「13:00–18:00」、full 是「09:00–18:00」
//    起 = full (09:00) → 結尾合理：full(18:00)、morning(12:00)、afternoon(18:00) 都可
//    起 = morning (09:00) → 同上
//    起 = afternoon (13:00) → 結尾合理：afternoon(18:00)、full(18:00)；morning(12:00) 不可
//    起 = custom → 結尾合理：preset_end_min > custom_start_min
fn is_end_preset_disabled(end_preset: &str, start_date: &str, end_date: &str, start_preset: &str, start_custom: &str) -> bool {
    if start_date.is_empty() || end_date.is_empty() || start_date != end_date { return false; }
    let s_min = hhmm_to_minutes(&preset_to_start_time(start_preset, start_custom)).unwrap_or(0);
    let end_min = match end_preset {
        "morning" => 12 * 60,
        "afternoon" | "full" => 18 * 60,
        _ => 18 * 60,
    };
    end_min <= s_min
}

// 檢查 HH:MM 是否落在營業時間 09:00–18:00 內（含邊界）
fn is_in_business_hours(hhmm: &str) -> bool {
    match hhmm_to_minutes(hhmm) {
        Some(m) => m >= 9 * 60 && m <= 18 * 60,
        None => false,
    }
}

fn hhmm_to_minutes(s: &str) -> Option<i32> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 { return None; }
    let h: i32 = parts[0].parse().ok()?;
    let m: i32 = parts[1].parse().ok()?;
    Some(h * 60 + m)
}

#[component]
fn RatioRows(rows: Vec<Value>) -> impl IntoView {
    let total: i64 = rows.iter().map(|m| n(m, "count")).sum();
    view! {
        <div class="ratio-list">
            {rows.into_iter().map(|m| {
                let label = s(&m, "label");
                let count = n(&m, "count");
                let pct = if total > 0 { count * 100 / total } else { 0 };
                let pct_label = nf(&m, "percent");
                let badge_class = status_badge_class(&label);
                view! {
                    <div class="ratio-row">
                        <div class="ratio-label"><span class=format!("status-badge {}", badge_class)>{label}</span></div>
                        <div class="ratio-bar-wrap">
                            <div class="ratio-bar" style=format!("width: {}%;", pct)></div>
                        </div>
                        <div class="ratio-value">{format!("{} ({:.1}%)", count, pct_label)}</div>
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

