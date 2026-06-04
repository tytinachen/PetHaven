use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};
use gloo_storage::{SessionStorage, Storage};
use crate::{CurrentUser, api};
use super::member::{status_badge_class, booking_type_label, NewAppointment};

fn fmt_payment_ts(ms: i64) -> String {
    if ms <= 0 { return String::new(); }
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    format!("{:04}-{:02}-{:02} {:02}:{:02}",
        d.get_full_year(), d.get_month()+1, d.get_date(),
        d.get_hours(), d.get_minutes())
}

// 把後端 method 轉成直觀文字
fn humanize_pay_method(m: &str) -> String {
    if m.is_empty() { return "—".to_string(); }
    match m {
        "現金" | "信用卡" | "轉帳" | "行動支付" => m.to_string(),
        "退款" => "退款".to_string(),
        other => other.to_string(),
    }
}

#[component]
pub fn FrontDeskPages(
    page: String,
    user: RwSignal<Option<CurrentUser>>,
    active_page: RwSignal<String>,
) -> impl IntoView {
    match page.as_str() {
        "fd_search" => view! { <CustomerSearch /> }.into_any(),
        "fd_new_customer" => view! { <NewCustomer active_page=active_page /> }.into_any(),
        "fd_appointments" => view! { <FdAppointments /> }.into_any(),
        "fd_new_appointment" => view! { <FdNewAppointment user=user active_page=active_page /> }.into_any(),
        "fd_payments" => view! { <FdPayments active_page=active_page /> }.into_any(),
        "fd_incidents" => view! { <FdIncidents active_page=active_page /> }.into_any(),
        "fd_consultations" => view! { <FdConsultations /> }.into_any(),
        "fd_delivery" => view! { <FdDelivery active_page=active_page /> }.into_any(),
        "fd_users_unlock" => view! { <FdUsersUnlock /> }.into_any(),
        "fd_pending_confirm" => view! { <FdPendingConfirm /> }.into_any(),
        _ => view! {
            <div>
                <h1 class="page-title">"前台工作台"</h1>
                <div class="alert alert-info">"請從左側選單選擇功能"</div>
            </div>
        }.into_any(),
    }
}

#[component]
fn CustomerSearch() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let results: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let searched = RwSignal::new(false);

    let do_search = move |_| {
        let q = query.get();
        if q.is_empty() { return; }
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/users/search?q={}", q)).await {
                results.set(v.as_array().cloned().unwrap_or_default());
                searched.set(true);
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"顧客查詢"</h1>
            <div class="card">
                <div class="flex gap-1">
                    <input type="text" placeholder="輸入姓名、帳號或電話"
                        style="flex:1"
                        on:input=move |e| query.set(event_target_value(&e))
                        on:keydown=move |e: web_sys::KeyboardEvent| {
                            if e.key() == "Enter" {
                                let q = query.get();
                                spawn_local(async move {
                                    if let Ok(v) = crate::api::get::<serde_json::Value>(&format!("/users/search?q={}", q)).await {
                                        results.set(v.as_array().cloned().unwrap_or_default());
                                        searched.set(true);
                                    }
                                });
                            }
                        } />
                    <button class="btn btn-primary" on:click=do_search>"搜尋"</button>
                </div>
            </div>
            {move || if searched.get() {
                view! {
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
                                            <td>{name}</td><td>{account}</td><td>{phone}</td>
                                            <td>{role}</td>
                                            <td><span class=match status.as_str() { "啟用" => "badge badge-green", "停用" => "badge badge-red", _ => "badge badge-gray" }>{status2}</span></td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                        {move || if results.get().is_empty() {
                            view! { <div class="text-muted" style="padding:1rem;text-align:center">"無搜尋結果"</div> }.into_any()
                        } else { view! { <span></span> }.into_any() }}
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}
        </div>
    }
}

#[component]
fn NewCustomer(active_page: RwSignal<String>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let do_create = move |_| {
        let ph = phone.get();
        if ph.is_empty() {
            error.set("電話為必填".to_string()); return;
        }
        let nm = name.get();
        spawn_local(async move {
            let body = json!({ "name": nm, "phone": ph });
            match api::post::<_, Value>("/users/new-customer", &body).await {
                Ok(_) => {
                    msg.set("客戶帳號建立成功，請通知客戶至登入頁面「首次啟用」以手機號碼設定帳號與密碼".to_string());
                    error.set(String::new());
                }
                Err(e) => { error.set(e); msg.set(String::new()); }
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"建立新客戶"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div class="card-title">"新客戶資料"</div>
                <div class="form-group"><label>"姓名"</label>
                    <input type="text" on:input=move |e| name.set(event_target_value(&e)) /></div>
                <div class="form-group"><label>"電話 *"</label>
                    <input type="tel" on:input=move |e| phone.set(event_target_value(&e)) /></div>
                <button class="btn btn-success" on:click=do_create>"建立客戶帳號"</button>
            </div>
        </div>
    }
}

/// 每日排程的狀態分區排序：待交付 → 待客戶確認 → 待服務 → 進行中 → 已完成 → 已取消。
/// 數字越小越前面；未知狀態排最後。
fn status_sort_rank(status: &str) -> u8 {
    match status {
        "服務完成_待交付" => 0,
        "待客戶確認"       => 1,
        "待服務"           => 2,
        "進行中"           => 3,
        "已完成"           => 4,
        "已取消"           => 5,
        _                  => 6,
    }
}

/// 取一筆預約用來排序的服務時間（毫秒）：美容用 serviceAt，旅宿用 checkInAt。
fn appt_sort_time(a: &Value) -> i64 {
    let s = a["serviceAt"].as_i64().unwrap_or(0);
    if s > 0 { return s; }
    let ci = a["checkInAt"].as_i64().unwrap_or(0);
    if ci > 0 { return ci; }
    i64::MAX // 無時間者排到該分區最後
}

#[component]
fn FdAppointments() -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let filter_status = RwSignal::new("".to_string());
    // 搜尋關鍵字：比對預約編號 / 會員姓名 / 寵物名稱，協助前台快速找資料
    let search = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    // FR-AD-07-A：協助修改 inline 編輯
    let expanded_id: RwSignal<Option<i64>> = RwSignal::new(None);
    let detail_items: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let edit_appt_kind: RwSignal<String> = RwSignal::new(String::new()); // "" 等待選 item
    let edit_item_id: RwSignal<i64> = RwSignal::new(0);
    let edit_date: RwSignal<String> = RwSignal::new(String::new());
    let edit_time: RwSignal<String> = RwSignal::new(String::new());
    let edit_check_in: RwSignal<String> = RwSignal::new(String::new());
    let edit_check_out: RwSignal<String> = RwSignal::new(String::new());
    // 改美容時段：以可用 slot 選擇（與會員端一致），須知道該預約的 pet_id 以查 slot
    let edit_pet_id: RwSignal<i64> = RwSignal::new(0);
    let edit_slots: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    // 選定 slot 帶出的美容師 id（"" = 沿用原美容師）
    let edit_picked_groomer: RwSignal<String> = RwSignal::new(String::new());

    let load = move || {
        let status = filter_status.get();
        spawn_local(async move {
            let url = if status.is_empty() {
                "/appointments".to_string()
            } else {
                format!("/appointments?status={}", js_sys::encode_uri_component(&status).as_string().unwrap_or_else(|| status.clone()))
            };
            if let Ok(v) = api::get::<Value>(&url).await {
                appointments.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    // 讀 ?focus=<id> 自動展開（從 FdPendingConfirm 跳過來時）
    let focus_id: Option<i64> = {
        let mut v: Option<i64> = None;
        if let Some(w) = web_sys::window() {
            if let Ok(href) = w.location().href() {
                if let Some(q) = href.split('?').nth(1) {
                    for kv in q.split('&') {
                        if let Some(val) = kv.strip_prefix("focus=") {
                            if let Ok(n) = val.parse::<i64>() { v = Some(n); }
                        }
                    }
                }
            }
        }
        v
    };

    let load_detail = move |appt_id: i64| {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                edit_pet_id.set(v["petId"].as_i64().unwrap_or(0));
                let items = v["serviceItems"].as_array().cloned().unwrap_or_default();
                detail_items.set(items);
            }
        });
    };

    // 查指定美容項目在某日期的可用時段（pet_id + date + service_id），結果放 edit_slots
    let load_edit_slots = move |svc_id: i64| {
        let pid = edit_pet_id.get_untracked();
        let date = edit_date.get_untracked();
        if pid <= 0 || date.len() < 10 || svc_id <= 0 { edit_slots.set(vec![]); return; }
        let url = format!("/services/available-slots?pet_id={}&date={}&service_ids={}", pid, &date[..10], svc_id);
        edit_slots.set(vec![]);
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let slots = v["slots"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default();
                edit_slots.set(slots);
            }
        });
    };

    // 取消單一服務項目（前台代客操作）
    let do_cancel_item = move |appt_id: i64, item_id: i64| {
        msg.set(String::new());
        spawn_local(async move {
            match api::put::<_, Value>(&format!("/appointments/{}/items/{}/cancel", appt_id, item_id), &json!({})).await {
                Ok(v) => {
                    let new_fee = v["newEstimatedFee"].as_i64().unwrap_or(0);
                    let cancelled = v["appointmentCancelled"].as_bool().unwrap_or(false);
                    if cancelled {
                        msg.set("此項目已取消，預約已無剩餘項目，整筆預約已取消。".to_string());
                        expanded_id.set(None);
                    } else {
                        msg.set(format!("此項目已取消，本次預估應付金額已更新為 ${}（費用於服務完成後結算）。", new_fee));
                        load_detail(appt_id);
                    }
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    let do_cancel = move |appt_id: i64| {
        spawn_local(async move {
            let body = json!({ "reason": "前台取消" });
            match api::put::<_, Value>(&format!("/appointments/{}/cancel", appt_id), &body).await {
                Ok(_) => { msg.set("已取消".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let do_confirm_cancel = move |appt_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/appointments/{}/confirm-cancel", appt_id), &body).await {
                Ok(_) => { msg.set("已代客戶取消".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let do_confirm_accept = move |appt_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/appointments/{}/confirm-accept", appt_id), &body).await {
                Ok(_) => { msg.set("已代客戶接受改派".to_string()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    // 修改美容 item（指定 service item）：時段由可用 slot 選定，連同該 slot 的美容師一併送出
    let do_modify_item = move |appt_id: i64| {
        let item_id = edit_item_id.get();
        let date = edit_date.get();
        let time = edit_time.get();
        if item_id == 0 || date.is_empty() || time.is_empty() {
            error.set("請選擇要修改的項目，並從可用時段中挑選一個時段".to_string()); return;
        }
        let dt = format!("{}T{}", date, time);
        let new_at = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&dt)).get_time() as i64;
        let picked = edit_picked_groomer.get();
        spawn_local(async move {
            let mut body = serde_json::Map::new();
            body.insert("service_at".to_string(), json!(new_at));
            // 帶出選定 slot 的美容師；若沒帶（理論上不會）後端維持原美容師
            if let Ok(gid) = picked.parse::<i64>() {
                if gid > 0 { body.insert("groomer_id".to_string(), json!(gid)); }
            }
            match api::put::<_, Value>(&format!("/appointments/{}/items/{}", appt_id, item_id), &Value::Object(body)).await {
                Ok(_) => {
                    msg.set("已協助修改服務時段，預約推回「待服務」".to_string());
                    expanded_id.set(None);
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    // 修改旅宿區間
    let do_modify_lodging = move |appt_id: i64| {
        let ci = edit_check_in.get();
        let co = edit_check_out.get();
        if ci.is_empty() || co.is_empty() {
            error.set("請填寫入住與退房日期".to_string()); return;
        }
        let ci_ts = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&format!("{}T15:00", ci))).get_time() as i64;
        let co_ts = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&format!("{}T11:00", co))).get_time() as i64;
        spawn_local(async move {
            let body = json!({ "check_in_at": ci_ts, "check_out_at": co_ts });
            match api::put::<_, Value>(&format!("/appointments/{}", appt_id), &body).await {
                Ok(_) => {
                    msg.set("已協助修改旅宿區間，預約推回「待服務」".to_string());
                    expanded_id.set(None);
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    // 若 URL 帶 focus，自動展開
    if let Some(id) = focus_id {
        expanded_id.set(Some(id));
        load_detail(id);
    }

    // 協助修改面板（展開在被點那一列正下方）。id = 該預約 id。
    let render_edit_panel = move |id: i64| {
        let kind = edit_appt_kind.get();
        view! {
            <div class="card" style="border-left:4px solid var(--caramel);margin:0.25rem 0">
                <div class="card-title">{format!("協助修改預約 #{}", id)}</div>
                {if kind == "grooming" {
                    view! {
                        <div>
                            <div class="form-group">
                                <label>"選擇要修改的美容項目"</label>
                                <select class="input"
                                    on:change=move |ev| {
                                        let v: i64 = event_target_value(&ev).parse().unwrap_or(0);
                                        edit_item_id.set(v);
                                        edit_time.set(String::new());
                                        edit_picked_groomer.set(String::new());
                                        let svc_id = detail_items.get_untracked().iter()
                                            .find(|it| it["id"].as_i64() == Some(v))
                                            .and_then(|it| it["serviceId"].as_i64()).unwrap_or(0);
                                        load_edit_slots(svc_id);
                                    }>
                                    <option value="0">"-- 請選擇 --"</option>
                                    {move || detail_items.get().iter().filter_map(|it| {
                                        let it_id = it["id"].as_i64().unwrap_or(0);
                                        let st = it["itemStatus"].as_str().unwrap_or("");
                                        let svc = it["serviceName"].as_str().unwrap_or("").to_string();
                                        let svc_type = it["serviceType"].as_str().unwrap_or("");
                                        if st != "待服務" || svc_type == "旅宿" { return None; }
                                        Some(view! {
                                            <option value={it_id.to_string()}>{format!("{} (item #{})", svc, it_id)}</option>
                                        })
                                    }).collect_view()}
                                </select>
                            </div>
                            {move || {
                                let iid = edit_item_id.get();
                                if iid > 0 {
                                    view! {
                                        <button class="btn btn-danger btn-sm" style="margin-bottom:0.6rem"
                                            on:click=move |_| do_cancel_item(id, iid)>"取消此項"</button>
                                    }.into_any()
                                } else { view! { <span></span> }.into_any() }
                            }}
                            <div class="form-group">
                                <label>"新日期"</label>
                                <input type="date" class="input"
                                    prop:value=move || edit_date.get()
                                    on:input=move |ev| {
                                        edit_date.set(event_target_value(&ev));
                                        edit_time.set(String::new());
                                        edit_picked_groomer.set(String::new());
                                        let svc_id = detail_items.get_untracked().iter()
                                            .find(|it| it["id"].as_i64() == Some(edit_item_id.get_untracked()))
                                            .and_then(|it| it["serviceId"].as_i64()).unwrap_or(0);
                                        load_edit_slots(svc_id);
                                    } />
                            </div>
                            <div class="form-group">
                                <label>"可用時段"</label>
                                {move || {
                                    if edit_item_id.get() == 0 {
                                        return view! { <div class="text-muted" style="font-size:0.8rem">"請先選擇要修改的項目"</div> }.into_any();
                                    }
                                    if edit_date.get().is_empty() {
                                        return view! { <div class="text-muted" style="font-size:0.8rem">"請先選擇日期"</div> }.into_any();
                                    }
                                    let slots = edit_slots.get();
                                    if slots.is_empty() {
                                        return view! { <div class="alert alert-error" style="font-size:0.85rem">"此日期無可用時段，請改選其他日期"</div> }.into_any();
                                    }
                                    view! {
                                        <div class="flex gap-1" style="flex-wrap:wrap">
                                            {slots.into_iter().map(|s| {
                                                let stype = s["type"].as_str().unwrap_or("bookable").to_string();
                                                let start = s["slotStart"].as_str().unwrap_or("").to_string();
                                                let gid = s["groomerId"].as_i64().unwrap_or(0);
                                                let gname = s["groomerName"].as_str().unwrap_or("").to_string();
                                                let label = if gname.is_empty() { start.clone() } else { format!("{} / {}", start, gname) };
                                                match stype.as_str() {
                                                    "bookable" => {
                                                        let start2 = start.clone();
                                                        let is_sel = move || edit_time.get() == start2 && edit_picked_groomer.get() == gid.to_string();
                                                        let start3 = start.clone();
                                                        view! {
                                                            <button
                                                                class=move || if is_sel() { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                on:click=move |_| {
                                                                    edit_time.set(start3.clone());
                                                                    edit_picked_groomer.set(gid.to_string());
                                                                }>{label}</button>
                                                        }.into_any()
                                                    }
                                                    "pet_conflict" => {
                                                        let reason = s["conflictReason"].as_str().unwrap_or("與此寵物其他服務時間衝突").to_string();
                                                        view! { <button class="btn btn-sm" disabled=true title=reason style="opacity:0.5">{label}</button> }.into_any()
                                                    }
                                                    _ => view! { <button class="btn btn-sm" disabled=true title="此時段不可預約" style="opacity:0.4">{label}</button> }.into_any(),
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                            <button class="btn btn-primary" on:click=move |_| do_modify_item(id)>"送出修改"</button>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div>
                            <div class="form-group">
                                <label>"新入住日期（15:00 入住）"</label>
                                <input type="date" class="input"
                                    prop:value=move || edit_check_in.get()
                                    on:input=move |ev| edit_check_in.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-group">
                                <label>"新退房日期（11:00 退房）"</label>
                                <input type="date" class="input"
                                    prop:value=move || edit_check_out.get()
                                    on:input=move |ev| edit_check_out.set(event_target_value(&ev)) />
                            </div>
                            <button class="btn btn-primary" on:click=move |_| do_modify_lodging(id)>"送出修改"</button>
                        </div>
                    }.into_any()
                }}
            </div>
        }
    };

    view! {
        <div>
            <h1 class="page-title">"預約管理"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div class="flex gap-1" style="align-items:center;flex-wrap:wrap">
                    <input type="text" class="input" style="max-width:18rem"
                        placeholder="搜尋預約編號 / 會員 / 寵物"
                        prop:value=move || search.get()
                        on:input=move |e| search.set(event_target_value(&e)) />
                    <select on:change=move |e| { filter_status.set(event_target_value(&e)); load(); }>
                        <option value="">"全部狀態"</option>
                        <option value="待服務">"待服務"</option>
                        <option value="待客戶確認">"待客戶確認"</option>
                        <option value="進行中">"進行中"</option>
                        <option value="服務完成_待交付">"待交付"</option>
                        <option value="已完成">"已完成"</option>
                        <option value="已取消">"已取消"</option>
                    </select>
                    {move || if !search.get().is_empty() {
                        view! { <button class="btn btn-sm btn-secondary" on:click=move |_| search.set(String::new())>"清除搜尋"</button> }.into_any()
                    } else { view! { <span></span> }.into_any() }}
                </div>
            </div>

            <div class="table-container">
                <table>
                    <thead><tr>
                        <th>"編號"</th><th>"會員"</th><th>"寵物"</th><th>"類型"</th>
                        <th>"時間"</th><th>"狀態"</th><th>"操作"</th>
                    </tr></thead>
                    <tbody>
                        {move || {
                          let kw = search.get().trim().to_lowercase();
                          let mut rows: Vec<Value> = appointments.get().into_iter().filter(|a| {
                              if kw.is_empty() { return true; }
                              let no = a["appointmentNo"].as_str().unwrap_or("").to_lowercase();
                              let mem = a["memberName"].as_str().unwrap_or("").to_lowercase();
                              let pet = a["petName"].as_str().unwrap_or("").to_lowercase();
                              no.contains(&kw) || mem.contains(&kw) || pet.contains(&kw)
                          }).collect();
                          // 先依狀態分區排序，分區內再依服務時間由近到遠（升冪）
                          rows.sort_by(|x, y| {
                              let rx = status_sort_rank(x["status"].as_str().unwrap_or(""));
                              let ry = status_sort_rank(y["status"].as_str().unwrap_or(""));
                              rx.cmp(&ry).then(appt_sort_time(x).cmp(&appt_sort_time(y)))
                          });
                          rows.iter().map(|a| {
                            let id = a["id"].as_i64().unwrap_or(0);
                            let appt_no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                            let member = a["memberName"].as_str().unwrap_or("").to_string();
                            let pet = a["petName"].as_str().unwrap_or("").to_string();
                            let btype = a["bookingType"].as_str().unwrap_or("").to_string();
                            // 時間欄位在後端是 BIGINT(毫秒)，序列化為數字，須用 as_i64 讀取
                            let service_at = a["serviceAt"].as_i64().unwrap_or(0);
                            let check_in_at = a["checkInAt"].as_i64().unwrap_or(0);
                            let check_out_at = a["checkOutAt"].as_i64().unwrap_or(0);
                            let time_display = if service_at > 0 {
                                fmt_payment_ts(service_at)
                            } else if check_in_at > 0 {
                                let ci = fmt_payment_ts(check_in_at);
                                if check_out_at > 0 {
                                    format!("{} ~ {}", ci, fmt_payment_ts(check_out_at))
                                } else { ci }
                            } else {
                                "—".to_string()
                            };
                            let status = a["status"].as_str().unwrap_or("").to_string();
                            let can_cancel = status == "待服務";
                            let can_modify = status == "待服務" || status == "待客戶確認";
                            let is_pending_confirm = status == "待客戶確認";
                            let status_cls = status_badge_class(&status);
                            let btype_clone = btype.clone();
                            view! {
                                <tr>
                                    <td>{appt_no}</td>
                                    <td>{member}</td>
                                    <td>{pet}</td>
                                    <td>{booking_type_label(&btype)}</td>
                                    <td>{time_display}</td>
                                    <td><span class=status_cls>{status.clone()}</span></td>
                                    <td>
                                        <div class="flex gap-1">
                                            {if can_modify {
                                                view! {
                                                    <button class="btn btn-warning btn-sm"
                                                        on:click=move |_| {
                                                            if expanded_id.get() == Some(id) {
                                                                expanded_id.set(None);
                                                            } else {
                                                                expanded_id.set(Some(id));
                                                                edit_item_id.set(0);
                                                                edit_date.set(String::new());
                                                                edit_time.set(String::new());
                                                                edit_check_in.set(String::new());
                                                                edit_check_out.set(String::new());
                                                                let kind = if btype_clone.contains("旅宿") { "lodging" } else { "grooming" };
                                                                edit_appt_kind.set(kind.to_string());
                                                                load_detail(id);
                                                            }
                                                        }>
                                                        {move || if expanded_id.get() == Some(id) { "收合" } else if is_pending_confirm { "協助修改" } else { "修改" }}
                                                    </button>
                                                }.into_any()
                                            } else { view! { <span></span> }.into_any() }}
                                            {if is_pending_confirm {
                                                view! {
                                                    <button class="btn btn-primary btn-sm" on:click=move |_| do_confirm_accept(id)>"接受改派"</button>
                                                    <button class="btn btn-outline btn-sm" on:click=move |_| do_confirm_cancel(id)>"代取消"</button>
                                                }.into_any()
                                            } else if can_cancel {
                                                view! {
                                                    <button class="btn btn-danger btn-sm" on:click=move |_| do_cancel(id)>"取消"</button>
                                                    <span></span>
                                                }.into_any()
                                            } else { view! { <span>"-"</span><span></span> }.into_any() }}
                                        </div>
                                    </td>
                                </tr>
                                // 展開的協助修改面板：插在被點那一列正下方
                                {move || if expanded_id.get() == Some(id) {
                                    view! {
                                        <tr><td colspan="7" style="background:#fffdf7;padding:0.5rem 1rem">
                                            {render_edit_panel(id)}
                                        </td></tr>
                                    }.into_any()
                                } else { view! { <tr style="display:none"></tr> }.into_any() }}
                            }
                          }).collect_view()
                        }}
                    </tbody>
                </table>
            </div>

        </div>
    }
}

#[component]
fn FdNewAppointment(user: RwSignal<Option<CurrentUser>>, active_page: RwSignal<String>) -> impl IntoView {
    // 步驟一：先查詢並選定要代為建立預約的會員。
    // 選定後，直接複用會員端的完整預約流程（NewAppointment），以 for_member 帶入目標會員，
    // 後續選寵物 / 服務 / 時段（含可用 slot、旅宿房間可用性）邏輯與會員端完全一致。
    let member_q = RwSignal::new(String::new());
    let member_results: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_member = RwSignal::new(0i64);
    let selected_member_name = RwSignal::new(String::new());

    let do_search_member = move || {
        let q = member_q.get();
        if q.trim().is_empty() { return; }
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/users/search?q={}", q)).await {
                member_results.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"代客建立預約"</h1>

            <div class="card">
                <div class="card-title">"步驟一：查找會員"</div>
                {move || if selected_member.get() == 0 {
                    view! {
                        <div>
                            <div class="flex gap-1">
                                <input type="text" placeholder="姓名（1字以上）／帳號／電話（2字以上）" style="flex:1"
                                    prop:value=move || member_q.get()
                                    on:input=move |e| member_q.set(event_target_value(&e))
                                    on:keydown=move |e: web_sys::KeyboardEvent| {
                                        if e.key() == "Enter" { e.prevent_default(); do_search_member(); }
                                    } />
                                <button class="btn btn-secondary" on:click=move |_| do_search_member()>"搜尋"</button>
                            </div>
                            {move || if !member_results.get().is_empty() {
                                view! {
                                    <div style="margin-top:0.5rem">
                                        {move || member_results.get().iter().map(|u| {
                                            let id = u["id"].as_i64().unwrap_or(0);
                                            let nm = u["name"].as_str().unwrap_or("").to_string();
                                            let acc = u["account"].as_str().unwrap_or("").to_string();
                                            let phone = u["phone"].as_str().unwrap_or("").to_string();
                                            let nm2 = nm.clone();
                                            view! {
                                                <div style="padding:0.5rem;cursor:pointer;border-bottom:1px solid #e2e8f0"
                                                    on:click=move |_| {
                                                        selected_member.set(id);
                                                        selected_member_name.set(nm2.clone());
                                                        member_results.set(vec![]);
                                                    }>
                                                    {format!("{} ({}){}", nm, acc, if phone.is_empty() { String::new() } else { format!("　{}", phone) })}
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="flex justify-between items-center">
                            <div class="alert alert-info" style="margin:0;flex:1">
                                {format!("正在為會員「{}」建立預約", selected_member_name.get())}
                            </div>
                            <button class="btn btn-secondary btn-sm" style="margin-left:0.75rem"
                                on:click=move |_| {
                                    // 重新選會員：清空並回到查詢
                                    selected_member.set(0);
                                    selected_member_name.set(String::new());
                                    member_q.set(String::new());
                                    member_results.set(vec![]);
                                }>"重新選擇會員"</button>
                        </div>
                    }.into_any()
                }}
            </div>

            // 選定會員後，複用會員端完整預約流程（代客模式）
            {move || {
                let mid = selected_member.get();
                if mid > 0 {
                    view! { <NewAppointment user=user active_page=active_page for_member=mid /> }.into_any()
                } else {
                    view! { <span></span> }.into_any()
                }
            }}
        </div>
    }
}

#[component]
fn FdPayments(active_page: RwSignal<String>) -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_appt = RwSignal::new(0i64);
    let selected_appt_no = RwSignal::new(String::new());
    let selected_detail: RwSignal<Option<Value>> = RwSignal::new(None);
    let paid_so_far = RwSignal::new(0i64);
    let cash_received = RwSignal::new(String::new());
    let pay_method = RwSignal::new("現金".to_string());
    let refund_amount = RwSignal::new(String::new());
    let refund_reason = RwSignal::new(String::new());
    let refund_scope = RwSignal::new("full".to_string()); // full / partial
    // 退款分頁專用：查詢與結果
    let refund_query = RwSignal::new(String::new());
    let refund_search_results: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let refund_searched = RwSignal::new(false);
    let refund_selected_appt = RwSignal::new(0i64);
    let refund_selected_detail: RwSignal<Option<Value>> = RwSignal::new(None);
    let refund_paid_total = RwSignal::new(0i64);
    let refund_already = RwSignal::new(0i64);
    // 部分項目退款時，已勾選的 service item id
    let refund_picked_items: RwSignal<Vec<i64>> = RwSignal::new(vec![]);
    let payments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());
    let tab = RwSignal::new("pay");

    let load_appts = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/appointments?status=服務完成_待交付").await {
                appointments.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    let load_payments = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/payments").await {
                payments.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load_appts();
    load_payments();

    // 選預約時，抓詳細資料 + 過去付款記錄，算出尚需收款金額
    let load_appt_detail = move |appt_id: i64| {
        if appt_id == 0 {
            selected_detail.set(None);
            paid_so_far.set(0);
            return;
        }
        spawn_local(async move {
            if let Ok(d) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                selected_detail.set(Some(d));
            }
            if let Ok(v) = api::get::<Value>(&format!("/payments?appointment_id={}", appt_id)).await {
                let sum: i64 = v.as_array().map(|arr| {
                    arr.iter().map(|p| {
                        let t = p["type"].as_str().unwrap_or("");
                        let amt = p["amount"].as_i64().unwrap_or(0);
                        if t == "payment" { amt } else { -amt }
                    }).sum()
                }).unwrap_or(0);
                paid_so_far.set(sum);
            }
        });
    };

    let do_pay = move |_| {
        let appt_id = selected_appt.get();
        let due = selected_detail.get()
            .and_then(|d| d.get("estimatedFee").and_then(|v| v.as_i64()))
            .unwrap_or(0) - paid_so_far.get();
        let received = cash_received.get().parse::<i64>().unwrap_or(0);

        if appt_id == 0 {
            error.set("請選擇預約".to_string()); return;
        }
        if due <= 0 {
            error.set("此預約已無需收款".to_string()); return;
        }
        if received < due {
            error.set(format!("實收金額不足，應收 NT$ {}", due)); return;
        }
        spawn_local(async move {
            // 只記應收金額為實際付款；找零不入帳
            let body = json!({ "appointment_id": appt_id, "amount": due, "method": pay_method.get() });
            match api::post::<_, Value>("/payments", &body).await {
                Ok(_) => {
                    // 留訊息給「交付確認」分頁，標出剛收款的預約
                    let _ = SessionStorage::set("delivery_highlight_appt", appt_id);
                    let _ = SessionStorage::set(
                        "delivery_highlight_msg",
                        format!("收款成功 NT$ {}，找零 NT$ {}，請完成交付。", due, received - due),
                    );
                    active_page.set("fd_delivery".to_string());
                }
                Err(e) => error.set(e),
            }
        });
    };

    // 退款查詢：用預約編號 / 姓名 / 電話 找已付款預約
    let do_refund_search = move || {
        let q = refund_query.get();
        let q_trim = q.trim().to_string();
        spawn_local(async move {
            // 後端會以 a.payment_status 過濾，並支援 a.appointment_no / u.name / u.phone 模糊比對
            let path = if q_trim.is_empty() {
                "/appointments?payment_status=已付款".to_string()
            } else {
                format!("/appointments?payment_status=已付款&q={}", q_trim)
            };
            if let Ok(v) = api::get::<Value>(&path).await {
                refund_search_results.set(v.as_array().cloned().unwrap_or_default());
                refund_searched.set(true);
            }
        });
    };

    // 選擇要退款的預約，抓詳細 + 已付款 / 已退款金額
    let pick_refund_appt = move |appt_id: i64| {
        refund_selected_appt.set(appt_id);
        error.set(String::new());
        msg.set(String::new());
        refund_picked_items.set(vec![]);
        // 清空查找欄與搜尋結果，讓詳情區成為唯一焦點
        refund_query.set(String::new());
        refund_search_results.set(vec![]);
        refund_searched.set(false);
        spawn_local(async move {
            if let Ok(d) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                refund_selected_detail.set(Some(d));
            }
            if let Ok(v) = api::get::<Value>(&format!("/payments?appointment_id={}", appt_id)).await {
                let arr = v.as_array().cloned().unwrap_or_default();
                let paid: i64 = arr.iter().filter(|p| p["type"].as_str() == Some("payment"))
                    .map(|p| p["amount"].as_i64().unwrap_or(0)).sum();
                let refunded: i64 = arr.iter().filter(|p| p["type"].as_str() == Some("refund"))
                    .map(|p| p["amount"].as_i64().unwrap_or(0)).sum();
                refund_paid_total.set(paid);
                refund_already.set(refunded);
                // 預設整筆退款金額為剩餘可退
                let remain = paid - refunded;
                refund_amount.set(remain.to_string());
                refund_scope.set("full".to_string());
            }
        });
    };

    // 部分項目退款：勾選/取消後重算金額
    let recalc_partial_amount = move || {
        let Some(d) = refund_selected_detail.get() else { return; };
        let items = d["serviceItems"].as_array().cloned().unwrap_or_default();
        let picked = refund_picked_items.get();
        let sum: i64 = items.iter().filter(|it| {
            let id = it["id"].as_i64().unwrap_or(0);
            let cancelled = it["itemStatus"].as_str() == Some("已取消");
            !cancelled && picked.contains(&id)
        }).map(|it| it["price"].as_i64().unwrap_or(0)).sum();
        // 不可超過剩餘可退
        let remain = refund_paid_total.get() - refund_already.get();
        let capped = sum.min(remain);
        refund_amount.set(capped.to_string());
    };

    let toggle_pick = move |item_id: i64| {
        refund_picked_items.update(|v| {
            if let Some(pos) = v.iter().position(|x| *x == item_id) {
                v.remove(pos);
            } else {
                v.push(item_id);
            }
        });
        recalc_partial_amount();
    };

    // 整筆 / 部分項目切換時調整金額預設值
    let set_scope = move |scope: &'static str| {
        refund_scope.set(scope.to_string());
        if scope == "full" {
            refund_picked_items.set(vec![]);
            let remain = refund_paid_total.get() - refund_already.get();
            refund_amount.set(remain.to_string());
        } else {
            // partial：等使用者勾選，先重算一次（可能為 0）
            recalc_partial_amount();
        }
    };

    let do_refund = move |_| {
        let appt_id = refund_selected_appt.get();
        let amt = refund_amount.get().parse::<i64>().unwrap_or(0);
        let scope = refund_scope.get();
        if appt_id == 0 {
            error.set("請先選擇要退款的預約".to_string()); return;
        }
        if amt <= 0 {
            error.set("退款金額須為正整數".to_string()); return;
        }
        let remain = refund_paid_total.get() - refund_already.get();
        if amt > remain {
            error.set(format!("退款金額不可超過剩餘可退金額 NT$ {}", remain)); return;
        }
        spawn_local(async move {
            let body = json!({
                "appointment_id": appt_id,
                "amount": amt,
                "method": "退款",
                "refund_scope": scope,
            });
            match api::post::<_, Value>("/payments/refund", &body).await {
                Ok(_) => {
                    msg.set(format!("退款成功 NT$ {}", amt));
                    error.set(String::new());
                    refund_amount.set(String::new());
                    refund_reason.set(String::new());
                    refund_selected_appt.set(0);
                    refund_selected_detail.set(None);
                    refund_paid_total.set(0);
                    refund_already.set(0);
                    refund_picked_items.set(vec![]);
                    refund_search_results.set(vec![]);
                    refund_searched.set(false);
                    refund_query.set(String::new());
                    load_payments();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"付款 / 退款"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="login-tabs">
                <button class=move || format!("login-tab{}", if tab.get() == "pay" { " active" } else { "" }) on:click=move |_| tab.set("pay")>"收款"</button>
                <button class=move || format!("login-tab{}", if tab.get() == "refund" { " active" } else { "" }) on:click=move |_| tab.set("refund")>"退款"</button>
                <button class=move || format!("login-tab{}", if tab.get() == "history" { " active" } else { "" }) on:click=move |_| tab.set("history")>"付款記錄"</button>
            </div>

            {move || { let tab_val = tab.get(); match &tab_val[..] {
                "pay" => view! {
                    <div class="card">
                        <div class="card-title">"收款作業"</div>
                        <div class="form-group"><label>"選擇待交付預約"</label>
                            <select on:change=move |e| {
                                let v = event_target_value(&e);
                                let id: i64 = v.parse().unwrap_or(0);
                                selected_appt.set(id);
                                selected_appt_no.set(v.clone());
                                cash_received.set(String::new());
                                error.set(String::new());
                                load_appt_detail(id);
                            }>
                                <option value="0">"-- 選擇預約 --"</option>
                                {move || appointments.get().iter().map(|a| {
                                    let id = a["id"].as_i64().unwrap_or(0);
                                    let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                    let member = a["memberName"].as_str().unwrap_or("").to_string();
                                    view! { <option value=id.to_string()>{format!("{} - {}", no, member)}</option> }
                                }).collect_view()}
                            </select>
                        </div>

                        {move || {
                            let Some(d) = selected_detail.get() else {
                                return view! { <div class="empty-hint">"請先選擇預約以顯示服務內容"</div> }.into_any();
                            };
                            let pet  = d["petName"].as_str().unwrap_or("").to_string();
                            let bt   = d["bookingType"].as_str().unwrap_or("").to_string();
                            let est  = d["estimatedFee"].as_i64().unwrap_or(0);
                            let items = d["serviceItems"].as_array().cloned().unwrap_or_default();
                            let paid = paid_so_far.get();
                            let due  = est - paid;

                            view! {
                                <div class="payment-summary">
                                    <div class="payment-meta">
                                        <span class="payment-meta-item"><strong>"寵物："</strong>{pet}</span>
                                        <span class="payment-meta-item"><strong>"預約類型："</strong>{bt}</span>
                                    </div>
                                    <div class="table-container">
                                        <table>
                                            <thead><tr>
                                                <th>"服務項目"</th><th>"類型"</th><th>"美容師"</th><th>"狀態"</th><th>"金額"</th>
                                            </tr></thead>
                                            <tbody>
                                                {items.iter().map(|it| {
                                                    let name = it["serviceName"].as_str().unwrap_or("").to_string();
                                                    let stype = it["serviceType"].as_str().unwrap_or("").to_string();
                                                    let groomer = it["groomerName"].as_str().unwrap_or("—").to_string();
                                                    let st = it["itemStatus"].as_str().unwrap_or("").to_string();
                                                    let price = it["price"].as_i64().unwrap_or(0);
                                                    let cancelled = st == "已取消";
                                                    let row_cls = if cancelled { "payment-row-cancelled" } else { "" };
                                                    view! {
                                                        <tr class=row_cls>
                                                            <td>{name}</td>
                                                            <td>{stype}</td>
                                                            <td>{groomer}</td>
                                                            <td>{st}</td>
                                                            <td>{if cancelled { "—".to_string() } else { format!("NT$ {}", price) }}</td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                    <div class="payment-totals">
                                        <div class="payment-total-row">
                                            <span>"應收總額"</span>
                                            <span>{format!("NT$ {}", est)}</span>
                                        </div>
                                        {if paid != 0 {
                                            view! {
                                                <div class="payment-total-row payment-total-paid">
                                                    <span>"已收款"</span>
                                                    <span>{format!("- NT$ {}", paid)}</span>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                        <div class="payment-total-row payment-total-due">
                                            <span>"本次應收"</span>
                                            <span>{format!("NT$ {}", due)}</span>
                                        </div>
                                    </div>
                                </div>
                            }.into_any()
                        }}

                        <div class="form-group"><label>"付款方式"</label>
                            <select on:change=move |e| pay_method.set(event_target_value(&e))>
                                <option value="現金">"現金"</option>
                                <option value="信用卡">"信用卡"</option>
                                <option value="轉帳">"轉帳"</option>
                                <option value="行動支付">"行動支付"</option>
                            </select>
                            <div class="text-muted" style="font-size:0.75rem;margin-top:0.25rem">
                                "（線上付款保留為未來擴充項，會員下單時直接於系統結帳）"
                            </div>
                        </div>
                        <div class="form-group"><label>"實際收到金額 (顧客支付)"</label>
                            <input type="number" placeholder="輸入顧客實際支付金額"
                                prop:value=move || cash_received.get()
                                on:input=move |e| cash_received.set(event_target_value(&e)) />
                        </div>

                        {move || {
                            let est = selected_detail.get()
                                .and_then(|d| d.get("estimatedFee").and_then(|v| v.as_i64()))
                                .unwrap_or(0);
                            let due = est - paid_so_far.get();
                            let received = cash_received.get().parse::<i64>().unwrap_or(0);
                            if selected_appt.get() == 0 || cash_received.get().is_empty() {
                                return view! { <span></span> }.into_any();
                            }
                            if received < due {
                                view! {
                                    <div class="payment-change payment-change-short">
                                        <span>"尚需收取"</span>
                                        <span>{format!("NT$ {}", due - received)}</span>
                                    </div>
                                }.into_any()
                            } else {
                                let change = received - due;
                                view! {
                                    <div class="payment-change payment-change-ok">
                                        <span>{if change == 0 { "找零".to_string() } else { "應找零".to_string() }}</span>
                                        <span>{format!("NT$ {}", change)}</span>
                                    </div>
                                }.into_any()
                            }
                        }}

                        <button class="btn btn-success" on:click=do_pay>"確認收款"</button>
                    </div>
                }.into_any(),
                "refund" => view! {
                    <div class="card">
                        <div class="card-title">"退款作業"</div>

                        <div class="form-group"><label>"查找預約"</label>
                            <div class="flex gap-1">
                                <input type="text" placeholder="輸入預約編號／顧客姓名／顧客電話"
                                    style="flex:1"
                                    prop:value=move || refund_query.get()
                                    on:input=move |e| refund_query.set(event_target_value(&e))
                                    on:keydown=move |e: web_sys::KeyboardEvent| {
                                        if e.key() == "Enter" {
                                            e.prevent_default();
                                            do_refund_search();
                                        }
                                    } />
                                <button class="btn btn-primary"
                                    on:click=move |_| do_refund_search()>"搜尋"</button>
                            </div>
                        </div>

                        {move || {
                            if !refund_searched.get() { return view! { <span></span> }.into_any(); }
                            let results = refund_search_results.get();
                            if results.is_empty() {
                                return view! { <div class="empty-hint">"查無可退款的預約"</div> }.into_any();
                            }
                            view! {
                                <div class="table-container" style="margin-bottom:0.8rem">
                                    <table>
                                        <thead><tr>
                                            <th>"預約編號"</th><th>"會員"</th><th>"寵物"</th>
                                            <th>"類型"</th><th>"金額"</th><th>"操作"</th>
                                        </tr></thead>
                                        <tbody>
                                            {results.into_iter().map(|a| {
                                                let id = a["id"].as_i64().unwrap_or(0);
                                                let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                                let member = a["memberName"].as_str().unwrap_or("").to_string();
                                                let pet = a["petName"].as_str().unwrap_or("").to_string();
                                                let bt = a["bookingType"].as_str().unwrap_or("").to_string();
                                                let fee = a["estimatedFee"].as_i64().unwrap_or(0);
                                                let selected = refund_selected_appt.get() == id;
                                                let row_cls = if selected { "row-highlight" } else { "" };
                                                view! {
                                                    <tr class=row_cls>
                                                        <td>{no}</td>
                                                        <td>{member}</td>
                                                        <td>{pet}</td>
                                                        <td>{bt}</td>
                                                        <td>{format!("NT$ {}", fee)}</td>
                                                        <td><button class="btn btn-secondary btn-sm"
                                                            on:click=move |_| pick_refund_appt(id)>"選取"</button></td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }}

                        {move || {
                            let Some(d) = refund_selected_detail.get() else {
                                return view! { <span></span> }.into_any();
                            };
                            let pet  = d["petName"].as_str().unwrap_or("").to_string();
                            let bt   = d["bookingType"].as_str().unwrap_or("").to_string();
                            let est  = d["estimatedFee"].as_i64().unwrap_or(0);
                            let items = d["serviceItems"].as_array().cloned().unwrap_or_default();
                            let paid = refund_paid_total.get();
                            let refunded = refund_already.get();
                            let remain = paid - refunded;

                            view! {
                                <div class="payment-summary">
                                    <div class="payment-meta">
                                        <span class="payment-meta-item"><strong>"寵物："</strong>{pet}</span>
                                        <span class="payment-meta-item"><strong>"預約類型："</strong>{bt}</span>
                                    </div>
                                    <div class="table-container">
                                        <table>
                                            <thead><tr>
                                                {move || if refund_scope.get() == "partial" {
                                                    view! { <th style="width:2.2rem"></th> }.into_any()
                                                } else { view! { <th style="display:none"></th> }.into_any() }}
                                                <th>"服務項目"</th><th>"類型"</th><th>"美容師"</th><th>"狀態"</th><th>"金額"</th>
                                            </tr></thead>
                                            <tbody>
                                                {items.iter().map(|it| {
                                                    let item_id = it["id"].as_i64().unwrap_or(0);
                                                    let name = it["serviceName"].as_str().unwrap_or("").to_string();
                                                    let stype = it["serviceType"].as_str().unwrap_or("").to_string();
                                                    let groomer = it["groomerName"].as_str().unwrap_or("—").to_string();
                                                    let st = it["itemStatus"].as_str().unwrap_or("").to_string();
                                                    let price = it["price"].as_i64().unwrap_or(0);
                                                    let cancelled = st == "已取消";
                                                    let row_cls = if cancelled { "payment-row-cancelled" } else { "" };
                                                    view! {
                                                        <tr class=row_cls>
                                                            {move || if refund_scope.get() == "partial" {
                                                                if cancelled {
                                                                    view! { <td></td> }.into_any()
                                                                } else {
                                                                    view! {
                                                                        <td>
                                                                            <input type="checkbox"
                                                                                prop:checked=move || refund_picked_items.get().contains(&item_id)
                                                                                on:change=move |_| toggle_pick(item_id) />
                                                                        </td>
                                                                    }.into_any()
                                                                }
                                                            } else { view! { <td style="display:none"></td> }.into_any() }}
                                                            <td>{name}</td>
                                                            <td>{stype}</td>
                                                            <td>{groomer}</td>
                                                            <td>{st}</td>
                                                            <td>{if cancelled { "—".to_string() } else { format!("NT$ {}", price) }}</td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                    <div class="payment-totals">
                                        <div class="payment-total-row">
                                            <span>"應收總額"</span>
                                            <span>{format!("NT$ {}", est)}</span>
                                        </div>
                                        <div class="payment-total-row payment-total-paid">
                                            <span>"已收款"</span>
                                            <span>{format!("NT$ {}", paid)}</span>
                                        </div>
                                        {if refunded > 0 {
                                            view! {
                                                <div class="payment-total-row payment-total-paid">
                                                    <span>"已退款"</span>
                                                    <span>{format!("- NT$ {}", refunded)}</span>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                        <div class="payment-total-row payment-total-due">
                                            <span>"剩餘可退"</span>
                                            <span>{format!("NT$ {}", remain)}</span>
                                        </div>
                                    </div>
                                </div>
                            }.into_any()
                        }}

                        {move || {
                            if refund_selected_appt.get() == 0 { return view! { <span></span> }.into_any(); }
                            // 計算可退項目（非取消）數量；只有 1 項時只能整筆退款
                            let refundable_item_count = refund_selected_detail.get()
                                .and_then(|d| d.get("serviceItems").and_then(|v| v.as_array()).cloned())
                                .map(|arr| arr.iter().filter(|it| it["itemStatus"].as_str() != Some("已取消")).count())
                                .unwrap_or(0);
                            let only_one_item = refundable_item_count <= 1;
                            view! {
                                <>
                                    <div class="form-group"><label>"退款範圍"</label>
                                        <div class="flex gap-1">
                                            <label class="radio-pill">
                                                <input type="radio" name="refund_scope" value="full"
                                                    prop:checked=move || refund_scope.get() == "full"
                                                    on:change=move |_| set_scope("full") />
                                                " 整筆退款"
                                            </label>
                                            {if only_one_item {
                                                view! {
                                                    <label class="radio-pill" style="opacity:0.5;cursor:not-allowed" title="此預約只有單一服務項目，僅能整筆退款">
                                                        <input type="radio" name="refund_scope" value="partial" disabled />
                                                        " 部分項目退款"
                                                    </label>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <label class="radio-pill">
                                                        <input type="radio" name="refund_scope" value="partial"
                                                            prop:checked=move || refund_scope.get() == "partial"
                                                            on:change=move |_| set_scope("partial") />
                                                        " 部分項目退款"
                                                    </label>
                                                }.into_any()
                                            }}
                                        </div>
                                        {move || if refund_scope.get() == "partial" {
                                            view! { <div class="empty-hint" style="text-align:left;padding:0.4rem 0 0 0">"請於上方項目列表勾選要退款的項目（已取消的項目不可退）"</div> }.into_any()
                                        } else if only_one_item {
                                            view! { <div class="empty-hint" style="text-align:left;padding:0.4rem 0 0 0">"此預約僅含單一服務項目，僅可整筆退款"</div> }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                    </div>
                                    <div class="form-group"><label>"退款金額（預設為剩餘可退，可修改）"</label>
                                        <input type="number" placeholder="輸入退款金額"
                                            prop:value=move || refund_amount.get()
                                            on:input=move |e| refund_amount.set(event_target_value(&e)) />
                                    </div>
                                    <div class="form-group"><label>"退款原因（可選）"</label>
                                        <textarea rows="2"
                                            prop:value=move || refund_reason.get()
                                            on:input=move |e| refund_reason.set(event_target_value(&e))></textarea>
                                    </div>
                                    <button class="btn btn-warning" on:click=do_refund>"確認退款"</button>
                                </>
                            }.into_any()
                        }}
                    </div>
                }.into_any(),
                _ => view! {
                    <div class="table-container">
                        <table>
                            <thead><tr><th>"預約ID"</th><th>"類型"</th><th>"金額"</th><th>"方式"</th><th>"操作員"</th><th>"時間"</th></tr></thead>
                            <tbody>
                                {move || payments.get().iter().map(|p| {
                                    let appt_id = p["appointmentId"].as_i64().unwrap_or(0);
                                    let ptype = p["type"].as_str().unwrap_or("").to_string();
                                    let amt = p["amount"].as_i64().unwrap_or(0);
                                    let method = humanize_pay_method(p["method"].as_str().unwrap_or(""));
                                    let operator = p["operatorName"].as_str().unwrap_or("").to_string();
                                    let paid_at = p["paidAt"].as_i64().unwrap_or(0);
                                    let scope = p["refundScope"].as_str().unwrap_or("");
                                    let type_cls = if ptype == "payment" { "badge badge-green" } else { "badge badge-orange" };
                                    let scope_label = match (ptype.as_str(), scope) {
                                        ("payment", _) => "付款".to_string(),
                                        ("refund", "full") => "退款（整筆）".to_string(),
                                        ("refund", "partial") => "退款（部分項目）".to_string(),
                                        ("refund", _) => "退款".to_string(),
                                        _ => ptype.clone(),
                                    };
                                    view! {
                                        <tr>
                                            <td>{appt_id.to_string()}</td>
                                            <td><span class=type_cls>{scope_label}</span></td>
                                            <td>{format!("${}", amt)}</td>
                                            <td>{method}</td>
                                            <td>{operator}</td>
                                            <td>{fmt_payment_ts(paid_at)}</td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any(),
            }}}
        </div>
    }
}

#[component]
fn FdIncidents(active_page: RwSignal<String>) -> impl IntoView {
    let incidents: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    // 從交付頁過來的提示：focus appt + 是否要在處理完返回交付
    let focus_appt = SessionStorage::get::<i64>("incident_focus_appt").unwrap_or(0);
    if focus_appt > 0 {
        let _ = SessionStorage::delete("incident_focus_appt");
    }
    let return_to_delivery = SessionStorage::get::<bool>("incident_return_to_delivery").unwrap_or(false);
    if return_to_delivery {
        let _ = SessionStorage::delete("incident_return_to_delivery");
    }
    if let Ok(hint_msg) = SessionStorage::get::<String>("incident_focus_msg") {
        msg.set(hint_msg);
        let _ = SessionStorage::delete("incident_focus_msg");
    }

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/incidents?status=未確認").await {
                incidents.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_ack = move |incident_id: i64, appt_id: i64| {
        spawn_local(async move {
            let body = json!({ "notes": "已確認" });
            match api::put::<_, Value>(&format!("/incidents/{}/acknowledge", incident_id), &body).await {
                Ok(_) => {
                    // 若是從交付頁過來、且該預約已無未確認回報，就跳回交付頁
                    if return_to_delivery && appt_id == focus_appt {
                        if let Ok(v) = api::get::<Value>(
                            &format!("/incidents?status=未確認&appointment_id={}", appt_id)
                        ).await {
                            let remaining = v.as_array().map(|a| a.len()).unwrap_or(0);
                            if remaining == 0 {
                                let _ = SessionStorage::set("delivery_return_highlight", appt_id);
                                let _ = SessionStorage::set(
                                    "delivery_return_msg",
                                    format!("預約 #{} 的異常回報已全部確認，可繼續交付。", appt_id),
                                );
                                active_page.set("fd_delivery".to_string());
                                return;
                            }
                        }
                    }
                    msg.set("已確認異常回報".to_string());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"異常回報確認"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-info">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if incidents.get().is_empty() {
                view! { <div class="alert alert-info">"目前無待確認的異常回報"</div> }.into_any()
            } else {
                view! {
                    <div>
                        {move || incidents.get().iter().map(|inc| {
                            let id = inc["id"].as_i64().unwrap_or(0);
                            let appt_id = inc["appointmentId"].as_i64().unwrap_or(0);
                            let appt_no = inc["appointmentNo"].as_str().unwrap_or("").to_string();
                            let member = inc["memberName"].as_str().unwrap_or("").to_string();
                            let pet = inc["petName"].as_str().unwrap_or("").to_string();
                            let pet_type = inc["petType"].as_str().unwrap_or("").to_string();
                            let booking_type = inc["bookingType"].as_str().unwrap_or("").to_string();
                            let sev = inc["severity"].as_str().unwrap_or("").to_string();
                            let desc = inc["content"].as_str()
                                .or_else(|| inc["description"].as_str()).unwrap_or("").to_string();
                            let groomer = inc["groomerName"].as_str().unwrap_or("").to_string();
                            let sev_cls = match sev.as_str() {
                                "嚴重" => "badge badge-red",
                                "中度" => "badge badge-orange",
                                _ => "badge badge-yellow",
                            };
                            let card_cls = if appt_id == focus_appt { "card row-highlight" } else { "card" };
                            let pet_label = if pet_type.is_empty() { pet } else { format!("{}（{}）", pet, pet_type) };
                            view! {
                                <div class=card_cls>
                                    <div class="flex justify-between items-center mb-1">
                                        <span style="font-weight:600">{format!("預約 {}（{}）", appt_no, booking_type_label(&booking_type))}</span>
                                        <span class=sev_cls>{format!("嚴重度：{}", sev)}</span>
                                    </div>
                                    <div class="text-muted" style="font-size:0.88rem">
                                        {format!("會員：{}　寵物：{}　美容師：{}", member, pet_label, groomer)}
                                    </div>
                                    <div style="margin:0.6rem 0;white-space:pre-wrap">{desc}</div>
                                    <button class="btn btn-primary btn-sm" on:click=move |_| do_ack(id, appt_id)>"確認此回報"</button>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn FdConsultations() -> impl IntoView {
    let consultations: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let replying_id = RwSignal::new(0i64);
    let reply_content = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/consultations?status=未回覆").await {
                consultations.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_reply = move |consultation_id: i64| {
        let content = reply_content.get();
        if content.trim().is_empty() { error.set("請填寫回覆內容".to_string()); return; }
        error.set(String::new());
        spawn_local(async move {
            let body = json!({ "content": content });
            match api::post::<_, Value>(&format!("/consultations/{}/reply", consultation_id), &body).await {
                Ok(_) => {
                    msg.set("已回覆，會員端可在「諮詢紀錄」中看到回覆內容".to_string());
                    replying_id.set(0);
                    reply_content.set(String::new());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"回覆諮詢"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if consultations.get().is_empty() {
                view! { <div class="alert alert-info">"目前無待回覆的諮詢"</div> }.into_any()
            } else {
                view! {
                    <div>
                        {move || consultations.get().iter().map(|c| {
                            let id = c["id"].as_i64().unwrap_or(0);
                            let content = c["content"].as_str().unwrap_or("").to_string();
                            let member = c["memberName"].as_str().unwrap_or("").to_string();
                            let created_at = c["createdAt"].as_i64().unwrap_or(0);
                            let created_label = fmt_payment_ts(created_at);
                            let is_replying = replying_id.get() == id;
                            view! {
                                <div class="card">
                                    <div class="flex justify-between mb-1">
                                        <span style="font-weight:600">{member}</span>
                                        <span class="text-muted" style="font-size:0.85rem">{created_label}</span>
                                    </div>
                                    <div style="margin-bottom:0.75rem;white-space:pre-wrap">{content}</div>
                                    {if is_replying {
                                        view! {
                                            <div>
                                                <textarea rows="3" placeholder="回覆內容"
                                                    prop:value=move || reply_content.get()
                                                    on:input=move |e| reply_content.set(event_target_value(&e))></textarea>
                                                <div class="btn-group">
                                                    <button class="btn btn-success btn-sm" on:click=move |_| do_reply(id)>"送出回覆"</button>
                                                    <button class="btn btn-secondary btn-sm" on:click=move |_| { reply_content.set(String::new()); replying_id.set(0); }>"取消"</button>
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <button class="btn btn-primary btn-sm" on:click=move |_| { reply_content.set(String::new()); replying_id.set(id); }>"回覆"</button>
                                        }.into_any()
                                    }}
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn FdDelivery(active_page: RwSignal<String>) -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    // 若是從「收款」分頁過來，會話中會有 hint：highlight 該預約 + 顯示成功訊息
    let highlight_id = SessionStorage::get::<i64>("delivery_highlight_appt").unwrap_or(0);
    if highlight_id > 0 {
        let _ = SessionStorage::delete("delivery_highlight_appt");
    }
    if let Ok(hint_msg) = SessionStorage::get::<String>("delivery_highlight_msg") {
        msg.set(hint_msg);
        let _ = SessionStorage::delete("delivery_highlight_msg");
    }
    // 由異常回報分頁返回後的提示
    if let Ok(hint_msg) = SessionStorage::get::<String>("delivery_return_msg") {
        msg.set(hint_msg);
        let _ = SessionStorage::delete("delivery_return_msg");
    }
    // 由異常回報分頁返回時，要重新標出該筆預約
    let return_highlight = SessionStorage::get::<i64>("delivery_return_highlight").unwrap_or(0);
    if return_highlight > 0 {
        let _ = SessionStorage::delete("delivery_return_highlight");
    }
    let highlight_id = if return_highlight > 0 { return_highlight } else { highlight_id };

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/appointments?status=服務完成_待交付").await {
                appointments.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_deliver = move |appt_id: i64| {
        spawn_local(async move {
            // 交付前先檢查是否有「未確認」的異常回報；如有，先轉到異常回報分頁處理
            if let Ok(v) = api::get::<Value>(&format!("/incidents?status=未確認&appointment_id={}", appt_id)).await {
                let arr = v.as_array().cloned().unwrap_or_default();
                if !arr.is_empty() {
                    let _ = SessionStorage::set("incident_focus_appt", appt_id);
                    let _ = SessionStorage::set("incident_return_to_delivery", true);
                    let _ = SessionStorage::set(
                        "incident_focus_msg",
                        format!("預約 #{} 有未確認的異常回報，請先確認後再交付。", appt_id),
                    );
                    active_page.set("fd_incidents".to_string());
                    return;
                }
            }
            let body = json!({});
            match api::put::<_, Value>(&format!("/appointments/{}/deliver", appt_id), &body).await {
                Ok(v) => {
                    // Rule: 若預約有特殊需求未完成，交付時系統提示
                    if let Some(warning) = v["warning"].as_str() {
                        msg.set(format!("交付完成。⚠️ {}", warning));
                    } else {
                        msg.set("交付完成，狀態已更新為已完成".to_string());
                    }
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"交付確認"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if appointments.get().is_empty() {
                view! { <div class="alert alert-info">"目前無待交付的預約"</div> }.into_any()
            } else {
                view! {
                    <div class="table-container">
                        <table>
                            <thead><tr><th>"預約編號"</th><th>"會員"</th><th>"寵物"</th><th>"類型"</th><th>"操作"</th></tr></thead>
                            <tbody>
                                {move || appointments.get().iter().map(|a| {
                                    let id = a["id"].as_i64().unwrap_or(0);
                                    let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                    let member = a["memberName"].as_str().unwrap_or("").to_string();
                                    let pet = a["petName"].as_str().unwrap_or("").to_string();
                                    let btype = a["bookingType"].as_str().unwrap_or("").to_string();
                                    let row_cls = if id == highlight_id { "row-highlight" } else { "" };
                                    view! {
                                        <tr class=row_cls>
                                            <td>{no}</td><td>{member}</td><td>{pet}</td>
                                            <td>{booking_type_label(&btype)}</td>
                                            <td><button class="btn btn-success btn-sm" on:click=move |_| do_deliver(id)>"確認交付"</button></td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn FdUsersUnlock() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let results: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let do_search = move |_| {
        let q = query.get();
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/users/search?q={}", q)).await {
                results.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };

    let do_unlock = move |user_id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/users/{}/unlock-reset", user_id), &body).await {
                Ok(_) => { msg.set("帳號已解鎖，使用者可重設密碼".to_string()); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"帳號解鎖"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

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
                    <thead><tr><th>"姓名"</th><th>"帳號"</th><th>"電話"</th><th>"狀態"</th><th>"操作"</th></tr></thead>
                    <tbody>
                        {move || results.get().iter().map(|u| {
                            let id = u["id"].as_i64().unwrap_or(0);
                            let name = u["name"].as_str().unwrap_or("").to_string();
                            let account = u["account"].as_str().unwrap_or("").to_string();
                            let phone = u["phone"].as_str().unwrap_or("-").to_string();
                            let status = u["accountStatus"].as_str().unwrap_or("").to_string();
                            view! {
                                <tr>
                                    <td>{name}</td><td>{account}</td>
                                    <td>{phone}</td>
                                    <td>{status}</td>
                                    <td><button class="btn btn-warning btn-sm" on:click=move |_| do_unlock(id)>"解鎖/允許重設密碼"</button></td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}


// ════════════════════════════════════════════════════════════════════════
// Feature: FR-AD-07 待聯絡客戶清單（資源異動造成「待客戶確認」的預約）
// ════════════════════════════════════════════════════════════════════════
#[component]
pub fn FdPendingConfirm() -> impl IntoView {
    let list: RwSignal<Vec<Value>> = RwSignal::new(Vec::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            // 後端 GET /appointments?status=待客戶確認
            if let Ok(v) = api::get::<Value>("/appointments?status=%E5%BE%85%E5%AE%A2%E6%88%B6%E7%A2%BA%E8%AA%8D").await {
                list.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_accept = move |id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/appointments/{}/confirm-accept", id), &body).await {
                Ok(_) => { msg.set(format!("已代客戶接受改派（預約 #{}）", id)); load(); }
                Err(e) => error.set(e),
            }
        });
    };
    let do_cancel = move |id: i64| {
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/appointments/{}/confirm-cancel", id), &body).await {
                Ok(_) => { msg.set(format!("已代客戶取消預約（#{}）", id)); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let fmt_dt = |ms: i64| {
        if ms <= 0 { return String::new(); }
        let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
        format!("{:04}-{:02}-{:02} {:02}:{:02}",
            d.get_full_year(), d.get_month()+1, d.get_date(),
            d.get_hours(), d.get_minutes())
    };

    view! {
        <div>
            <h1 class="page-title">"待聯絡客戶"</h1>
            <p class="text-muted" style="font-size:0.9rem">
                "因資源異動而需請客戶確認的預約清單。請逐筆電話聯絡客戶，並代為操作「接受改派」或「取消」；若客戶要改期，請點開預約後走修改預約流程。"
            </p>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <table class="table">
                <thead><tr>
                    <th>"預約編號"</th><th>"會員"</th><th>"電話"</th>
                    <th>"原服務時間"</th><th>"異動原因"</th><th>"操作"</th>
                </tr></thead>
                <tbody>
                    {move || list.get().iter().map(|a| {
                        let id = a["id"].as_i64().unwrap_or(0);
                        let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                        let nm = a.get("memberName").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let ph = a.get("memberPhone").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let service_at = a.get("serviceAt").and_then(|x| x.as_i64())
                            .or_else(|| a.get("checkInAt").and_then(|x| x.as_i64())).unwrap_or(0);
                        let reason = a.get("confirmRequiredReason").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        view! {
                            <tr>
                                <td>{no}</td>
                                <td>{nm}</td>
                                <td>{ph}</td>
                                <td>{fmt_dt(service_at)}</td>
                                <td style="font-size:0.85rem;max-width:280px">{reason}</td>
                                <td>
                                    <div class="flex gap-1">
                                        <button class="btn btn-primary btn-sm" on:click=move |_| do_accept(id)>"接受改派"</button>
                                        <button class="btn btn-secondary btn-sm"
                                            on:click=move |_| {
                                                // 跳到「所有預約」，?focus=<id> 讓該頁自動展開該筆
                                                if let Some(w) = web_sys::window() {
                                                    let _ = w.location().set_href(&format!("/dashboard/fd_appointments?focus={}", id));
                                                }
                                            }>
                                            "協助修改"
                                        </button>
                                        <button class="btn btn-outline btn-sm" on:click=move |_| do_cancel(id)>"取消"</button>
                                    </div>
                                </td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
}
