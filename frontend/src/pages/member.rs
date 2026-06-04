use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};
use gloo_storage::{SessionStorage, Storage};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;
use crate::{CurrentUser, api, media_url};
use crate::pages::pet_visual::{breed_image, breeds_for};

/// One occurrence of a grooming service within a booking.
/// Each row in the multi-time STEP 4 builder is one of these.
#[derive(Clone, Debug)]
pub struct GroomingItem {
    pub service_id: i64,
    pub date: String,        // "YYYY-MM-DD"
    pub time: String,        // "HH:MM"
    pub groomer_id: String,  // "" = 隨機分配
    /// Available slots for this item's date (cached so each row can render its own picker).
    pub slots: Vec<Value>,
    /// Calendar viewport per row (defaults to today).
    pub cal_year: i32,
    pub cal_month: i32,
    /// Per-row date-status map (date → "available" | "no_slots" | "no_resource" | "past")
    /// Each row fetches independently because durations differ → availability differs.
    pub date_status: std::collections::HashMap<String, String>,
}

impl GroomingItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let sid = v["serviceId"].as_i64()?;
        let now = js_sys::Date::new_0();
        Some(Self {
            service_id: sid,
            date: v["date"].as_str().unwrap_or("").to_string(),
            time: v["time"].as_str().unwrap_or("").to_string(),
            groomer_id: v["groomerId"].as_str().unwrap_or("").to_string(),
            slots: vec![],
            cal_year: v["calYear"].as_i64().map(|n| n as i32)
                .unwrap_or_else(|| now.get_full_year() as i32),
            cal_month: v["calMonth"].as_i64().map(|n| n as i32)
                .unwrap_or_else(|| now.get_month() as i32 + 1),
            date_status: std::collections::HashMap::new(),
        })
    }
    pub fn to_json(&self) -> Value {
        json!({
            "serviceId": self.service_id,
            "date": self.date,
            "time": self.time,
            "groomerId": self.groomer_id,
            "calYear": self.cal_year,
            "calMonth": self.cal_month,
        })
    }
    /// "YYYY-MM-DDTHH:MM" or empty if either part missing.
    pub fn service_at(&self) -> String {
        if self.date.is_empty() || self.time.is_empty() { String::new() }
        else { format!("{}T{}", self.date, self.time) }
    }
    pub fn new(service_id: i64) -> Self {
        let now = js_sys::Date::new_0();
        Self {
            service_id,
            date: String::new(),
            time: String::new(),
            groomer_id: String::new(),
            slots: vec![],
            cal_year: now.get_full_year() as i32,
            cal_month: now.get_month() as i32 + 1,
            date_status: std::collections::HashMap::new(),
        }
    }
}

#[component]
pub fn MemberPages(
    page: String,
    user: RwSignal<Option<CurrentUser>>,
    active_page: RwSignal<String>,
) -> impl IntoView {
    match page.as_str() {
        "appointments" => view! { <MyAppointments user=user active_page=active_page /> }.into_any(),
        "new_appointment" => view! { <NewAppointment user=user active_page=active_page /> }.into_any(),
        "pets" => view! { <MyPets user=user /> }.into_any(),
        "consultations" => view! { <MyConsultations user=user /> }.into_any(),
        "reviews" => view! { <MyReviews user=user /> }.into_any(),
        "history" => view! { <MyHistory /> }.into_any(),
        "services" => view! { <ServiceList /> }.into_any(),
        _ => view! { <MemberHome user=user active_page=active_page /> }.into_any(),
    }
}

#[component]
fn MemberHome(user: RwSignal<Option<CurrentUser>>, active_page: RwSignal<String>) -> impl IntoView {
    let name = move || user.get().map(|u| u.name.clone()).unwrap_or_default();

    // Onboarding: show if is_first_login AND not yet dismissed
    let dismissed_key = "pet_onboarding_dismissed";
    let is_dismissed = gloo_storage::LocalStorage::get::<bool>(dismissed_key).unwrap_or(false);
    let is_first = move || user.get().map(|u| u.is_first_login).unwrap_or(false);
    let show_onboarding = RwSignal::new(is_first() && !is_dismissed);

    // Onboarding form state: "hidden" | "form"
    let onboarding_step: RwSignal<&'static str> = RwSignal::new("hidden");

    // Quick add pet fields
    let ob_name = RwSignal::new(String::new());
    let ob_type = RwSignal::new("狗".to_string());
    let ob_breed = RwSignal::new(String::new());
    let ob_age = RwSignal::new(String::new());
    let ob_vaccine = RwSignal::new(String::new());
    let ob_vaccinated = RwSignal::new(false);
    let ob_photo_file: RwSignal<Option<web_sys::File>> = RwSignal::new(None);
    let ob_photo_preview = RwSignal::new(String::new()); // object URL for preview
    let ob_error = RwSignal::new(String::new());
    let ob_loading = RwSignal::new(false);

    let dismiss = move || {
        let _ = gloo_storage::LocalStorage::set(dismissed_key, true);
        // Also clear is_first_login from stored CurrentUser so it won't show again on refresh
        if let Some(mut cu) = user.get() {
            cu.is_first_login = false;
            let _ = gloo_storage::LocalStorage::set("current_user", serde_json::to_string(&cu).unwrap());
            user.set(Some(cu));
        }
        show_onboarding.set(false);
    };

    let do_quick_add = move |_| {
        let nm = ob_name.get();
        if nm.is_empty() { ob_error.set("請填寫寵物名稱".to_string()); return; }
        let age_str = ob_age.get();
        if !age_str.is_empty() {
            if age_str.parse::<u32>().map(|a| a == 0).unwrap_or(true) {
                ob_error.set("年齡須為正整數".to_string()); return;
            }
        }
        ob_loading.set(true);
        ob_error.set(String::new());
        let vaccine_val = {
            let v = ob_vaccine.get();
            if v.is_empty() && ob_vaccinated.get() { "已施打".to_string() } else { v }
        };
        let photo_file = ob_photo_file.get();
        spawn_local(async move {
            let breed_val = ob_breed.get().trim().to_string();
            let body = json!({
                "name": nm,
                "pet_type": ob_type.get(),
                "breed": if breed_val.is_empty() { serde_json::Value::Null } else { json!(breed_val) },
                "age": age_str.parse::<u32>().ok(),
                "vaccine_info": if vaccine_val.is_empty() { serde_json::Value::Null } else { json!(vaccine_val) },
            });
            match api::post::<_, serde_json::Value>("/pets", &body).await {
                Ok(resp) => {
                    // Upload photo if selected
                    if let Some(file) = photo_file {
                        if let Some(pet_id) = resp["petId"].as_i64() {
                            let _ = api::upload_photo(&format!("/pets/{}/photo", pet_id), file).await;
                        }
                    }
                    let _ = gloo_storage::LocalStorage::set(dismissed_key, true);
                    if let Some(mut cu) = user.get() {
                        cu.is_first_login = false;
                        let _ = gloo_storage::LocalStorage::set("current_user", serde_json::to_string(&cu).unwrap());
                        user.set(Some(cu));
                    }
                    show_onboarding.set(false);
                    active_page.set("pets".to_string());
                }
                Err(e) => { ob_error.set(e); ob_loading.set(false); }
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">{move || format!("歡迎回來，{}！", name())}</h1>

            // ── Onboarding prompt card ──
            {move || if show_onboarding.get() {
                view! {
                    <div class="onboarding-card">
                        {move || if onboarding_step.get() == "form" {
                            // ── Quick add form ──
                            view! {
                                <div>
                                    <div style="display:flex;align-items:center;gap:0.6rem;margin-bottom:1.2rem">
                                        <span style="font-size:1.5rem">"🐾"</span>
                                        <div>
                                            <div style="font-weight:800;font-size:1.05rem;color:var(--caramel)">"新增你的第一隻寵物"</div>
                                            <div style="font-size:0.82rem;color:var(--text-soft)">"只需填寫名稱和類型，其他都是選填"</div>
                                        </div>
                                    </div>

                                    {move || if !ob_error.get().is_empty() {
                                        view! { <div class="alert alert-error" style="margin-bottom:0.8rem">{ob_error.get()}</div> }.into_any()
                                    } else { view! { <span></span> }.into_any() }}

                                    // Row 1: name + type (required)
                                    <div style="display:grid;grid-template-columns:1fr 1fr;gap:0.8rem;margin-bottom:0.8rem">
                                        <div class="form-group" style="margin-bottom:0">
                                            <label>"寵物名稱 *"</label>
                                            <input type="text" placeholder="如：Mochi"
                                                prop:value=move || ob_name.get()
                                                on:input=move |e| ob_name.set(event_target_value(&e)) />
                                        </div>
                                        <div class="form-group" style="margin-bottom:0">
                                            <label>"動物類型 *"</label>
                                            <select on:change=move |e| ob_type.set(event_target_value(&e))>
                                                <option value="狗">"🐕 狗"</option>
                                                <option value="貓">"🐈 貓"</option>
                                                <option value="倉鼠">"🐹 倉鼠"</option>
                                                <option value="天竺鼠">"🐾 天竺鼠"</option>
                                                <option value="兔子">"🐇 兔子"</option>
                                            </select>
                                        </div>
                                    </div>

                                    // Row 2: breed + age (optional)
                                    <div style="display:grid;grid-template-columns:1fr 1fr;gap:0.8rem;margin-bottom:0.8rem">
                                        <div class="form-group" style="margin-bottom:0">
                                            <label style="color:var(--text-soft)">"品種"<span class="optional-tag">"（選填）"</span></label>
                                            {move || {
                                                let cur_type = ob_type.get();
                                                let opts = breeds_for(&cur_type);
                                                let cur_breed = ob_breed.get();
                                                let is_other = !cur_breed.is_empty() && !opts.contains(&cur_breed.as_str());
                                                let select_val = if cur_breed.is_empty() { String::new() } else if is_other { "__other__".to_string() } else { cur_breed.clone() };
                                                view! {
                                                    <select on:change=move |e| {
                                                        let v = event_target_value(&e);
                                                        if v == "__other__" { ob_breed.set(" ".to_string()); }
                                                        else { ob_breed.set(v); }
                                                    }>
                                                        <option value="" selected=select_val.is_empty()>"-- 請選擇 --"</option>
                                                        {opts.iter().map(|b| {
                                                            let sel = &select_val == b;
                                                            view! { <option value={*b} selected=sel>{*b}</option> }
                                                        }).collect_view()}
                                                        <option value="__other__" selected=is_other>"其他（手動輸入）"</option>
                                                    </select>
                                                    {if is_other {
                                                        view! {
                                                            <input type="text" placeholder="請輸入品種" style="margin-top:0.3rem"
                                                                prop:value=move || ob_breed.get().trim_start().to_string()
                                                                on:input=move |e| ob_breed.set(event_target_value(&e)) />
                                                        }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}
                                                }
                                            }}
                                        </div>
                                        <div class="form-group" style="margin-bottom:0">
                                            <label style="color:var(--text-soft)">"年齡（歲）"<span class="optional-tag">"（選填）"</span></label>
                                            <input type="number" min="1" step="1" placeholder="如：3"
                                                on:input=move |e| ob_age.set(event_target_value(&e)) />
                                        </div>
                                    </div>

                                    // Row 3: vaccine (optional) with checkbox shortcut
                                    <div style="margin-bottom:0.8rem">
                                        <label style="color:var(--text-soft)">"疫苗資訊"<span class="optional-tag">"（選填）"</span></label>
                                        <div style="display:flex;align-items:center;gap:0.8rem;margin-top:0.3rem">
                                            <label style="display:flex;align-items:center;gap:0.4rem;font-size:0.88rem;color:var(--text-mid);cursor:pointer;white-space:nowrap">
                                                <input type="checkbox"
                                                    on:change=move |e| {
                                                        use wasm_bindgen::JsCast;
                                                        let checked = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap().checked();
                                                        ob_vaccinated.set(checked);
                                                        if checked && ob_vaccine.get().is_empty() {
                                                            ob_vaccine.set("已施打".to_string());
                                                        } else if !checked && ob_vaccine.get() == "已施打" {
                                                            ob_vaccine.set(String::new());
                                                        }
                                                    } />
                                                "已施打疫苗"
                                            </label>
                                            <input type="text" placeholder="詳細說明，如：三合一、狂犬病"
                                                style="flex:1"
                                                prop:value=move || ob_vaccine.get()
                                                on:input=move |e| ob_vaccine.set(event_target_value(&e)) />
                                        </div>
                                    </div>

                                    // Row 4: photo upload (optional)
                                    <div style="margin-bottom:1.2rem">
                                        <label style="color:var(--text-soft)">"寵物照片"<span class="optional-tag">"（選填，JPG / PNG）"</span></label>
                                        <div class="photo-upload-row">
                                            <label class="photo-upload-btn">
                                                <span class="ms">"photo_camera"</span>" 選擇照片"
                                                <input type="file" accept="image/jpeg,image/png" style="display:none"
                                                    on:change=move |e| {
                                                        use wasm_bindgen::JsCast;
                                                        let input = e.target().unwrap()
                                                            .dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                        if let Some(files) = input.files() {
                                                            if let Some(file) = files.get(0) {
                                                                // Create object URL for preview
                                                                if let Ok(url) = web_sys::Url::create_object_url_with_blob(&file) {
                                                                    ob_photo_preview.set(url);
                                                                }
                                                                ob_photo_file.set(Some(file));
                                                            }
                                                        }
                                                    } />
                                            </label>
                                            {move || {
                                                let f = ob_photo_file.get();
                                                if f.is_some() {
                                                    let name = f.unwrap().name();
                                                    view! { <span class="photo-filename">{name}</span> }.into_any()
                                                } else {
                                                    view! { <span class="photo-filename" style="color:var(--text-light)">"未選擇"</span> }.into_any()
                                                }
                                            }}
                                        </div>
                                        {move || {
                                            let preview = ob_photo_preview.get();
                                            if !preview.is_empty() {
                                                view! {
                                                    <img src=preview
                                                        style="margin-top:0.5rem;height:80px;border-radius:8px;object-fit:cover;border:1.5px solid var(--latte)"
                                                        alt="預覽" />
                                                }.into_any()
                                            } else { view! { <span></span> }.into_any() }
                                        }}
                                    </div>

                                    <div style="display:flex;gap:0.8rem">
                                        <button class="btn btn-primary"
                                            style="flex:1"
                                            disabled=move || ob_loading.get()
                                            on:click=do_quick_add>
                                            {move || if ob_loading.get() { "新增中…" } else { "✓ 完成新增" }}
                                        </button>
                                        <button class="btn"
                                            on:click=move |_| dismiss()>
                                            "稍後再說"
                                        </button>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            // ── Prompt card ──
                            view! {
                                <div style="display:flex;align-items:flex-start;gap:1rem">
                                    <div style="font-size:2.2rem;flex-shrink:0">"🐾"</div>
                                    <div style="flex:1">
                                        <div style="font-weight:800;font-size:1rem;color:var(--caramel);margin-bottom:0.25rem">
                                            "讓預約更快速"
                                        </div>
                                        <div style="font-size:0.88rem;color:var(--text-mid);margin-bottom:1rem;line-height:1.55">
                                            "先新增你的寵物資料（只需 10 秒），之後預約時就不用重複填寫囉！"
                                        </div>
                                        <div style="display:flex;gap:0.7rem;flex-wrap:wrap">
                                            <button class="btn btn-primary"
                                                style="font-size:0.88rem;padding:0.42rem 1.2rem"
                                                on:click=move |_| onboarding_step.set("form")>
                                                "立即新增"
                                            </button>
                                            <button class="btn"
                                                style="font-size:0.88rem;padding:0.42rem 1rem;color:var(--text-soft)"
                                                on:click=move |_| dismiss()>
                                                "稍後再說"
                                            </button>
                                        </div>
                                    </div>
                                    <button
                                        style="background:none;border:none;cursor:pointer;font-size:1.1rem;color:var(--text-light);padding:0;line-height:1;flex-shrink:0"
                                        title="關閉"
                                        on:click=move |_| dismiss()>
                                        "✕"
                                    </button>
                                </div>
                            }.into_any()
                        }}
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            <div class="stats-grid">
                <div class="stat-card" style="cursor:pointer" on:click=move |_| active_page.set("appointments".to_string())>
                    <div class="stat-number">"→"</div>
                    <div class="stat-label">"我的預約"</div>
                </div>
                <div class="stat-card" style="cursor:pointer" on:click=move |_| active_page.set("pets".to_string())>
                    <div class="stat-number">"→"</div>
                    <div class="stat-label">"寵物資料"</div>
                </div>
                <div class="stat-card" style="cursor:pointer" on:click=move |_| active_page.set("consultations".to_string())>
                    <div class="stat-number">"→"</div>
                    <div class="stat-label">"諮詢紀錄"</div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn MyAppointments(user: RwSignal<Option<CurrentUser>>, active_page: RwSignal<String>) -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());
    // Detail panel state; modify-appointment edits inline inside this panel
    let detail_id: RwSignal<Option<i64>> = RwSignal::new(None);
    let detail_data: RwSignal<Option<Value>> = RwSignal::new(None);
    // Per-item edit drafts: item_id → (service_at, groomer_id) for the row currently being edited.
    // `editing_item_id = Some(id)` means that row's form is open.
    let editing_item_id: RwSignal<Option<i64>> = RwSignal::new(None);
    // Date picked in the edit form ("YYYY-MM-DD"). Changing this triggers slot fetch.
    let edit_item_date: RwSignal<String> = RwSignal::new(String::new());
    // Slot list for the currently-edited item's date (raw response from /services/available-slots)
    let edit_item_slots: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    // Picked time ("HH:MM") and groomer (from the slot button click)
    let edit_item_time: RwSignal<String> = RwSignal::new(String::new());
    let edit_item_picked_groomer: RwSignal<String> = RwSignal::new(String::new());
    // Groomer assignment mode for the edit form: "__keep__" / "__pick__" (from slot) / "__random__"
    let edit_item_groomer_mode: RwSignal<String> = RwSignal::new("__keep__".to_string());
    // The pet_id of the appointment currently being viewed (needed to fetch slots)
    let edit_pet_id: RwSignal<i64> = RwSignal::new(0);
    // Lodging edit (whole-appointment); shown alongside item rows when bookingType contains 旅宿
    let editing_lodging: RwSignal<bool> = RwSignal::new(false);
    let edit_check_in_at: RwSignal<String> = RwSignal::new(String::new());
    let edit_check_out_at: RwSignal<String> = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            // 管理預約只顯示進行中的（尚未交付或未付款）；已完成且已付款、已取消歸入「歷史紀錄」分頁
            match api::get::<Value>("/appointments?type=upcoming").await {
                Ok(v) => appointments.set(v.as_array().cloned().unwrap_or_default()),
                Err(e) => error.set(e),
            }
        });
    };
    load();

    // 定期 polling：前台改期或其他角色操作後，會員停留在此頁也能看到最新狀態。
    // 自我清理：當這個元件被替換掉（切到別頁），appointments signal 會 dispose，
    // 下次 tick 偵測到後就 clearInterval，避免殭屍 timer。
    {
        use wasm_bindgen::prelude::Closure;
        use wasm_bindgen::JsCast;
        use std::cell::Cell;
        use std::rc::Rc;
        let window = web_sys::window().unwrap();
        let handle: Rc<Cell<i32>> = Rc::new(Cell::new(0));
        let handle_for_cb = handle.clone();
        let cb = Closure::wrap(Box::new(move || {
            if appointments.is_disposed() {
                if let Some(w) = web_sys::window() {
                    w.clear_interval_with_handle(handle_for_cb.get());
                }
                return;
            }
            load();
        }) as Box<dyn Fn()>);
        if let Ok(id) = window.set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(), 15_000)
        {
            handle.set(id);
        }
        cb.forget();
    }

    let do_cancel = move |appt_id: i64| {
        msg.set(String::new());
        spawn_local(async move {
            let body = json!({ "reason": "會員取消" });
            match api::put::<_, Value>(&format!("/appointments/{}/cancel", appt_id), &body).await {
                Ok(_) => { msg.set("預約已取消".to_string()); load(); }
                Err(e) => msg.set(e),
            }
        });
    };

    // Modify one grooming item's service_at / groomer. Uses the new per-item endpoint.
    // Fetch slots for the edit form's date+service. Uses pet_id from the current detail panel.
    // Stores result in edit_item_slots (same shape as available-slots elsewhere).
    let load_edit_slots = move |svc_id: i64| {
        let pid = edit_pet_id.get_untracked();
        let date = edit_item_date.get_untracked();
        if pid <= 0 || date.len() < 10 { edit_item_slots.set(vec![]); return; }
        let url = format!("/services/available-slots?pet_id={}&date={}&service_ids={}", pid, &date[..10], svc_id);
        edit_item_slots.set(vec![]);
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let slots = v["slots"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default();
                edit_item_slots.set(slots);
            }
        });
    };

    // Submit edited item: build service_at from edit_item_date + edit_item_time;
    // resolve groomer_id from edit_item_groomer_mode ("__keep__" / "__pick__" / "__random__")
    let do_save_item = move |appt_id: i64, item_id: i64| {
        let date = edit_item_date.get();
        let time = edit_item_time.get();
        if date.is_empty() || time.is_empty() {
            msg.set("請選擇日期與時段".to_string()); return;
        }
        let mode = edit_item_groomer_mode.get();
        let picked = edit_item_picked_groomer.get();
        let service_at = format!("{}T{}", date, time);
        spawn_local(async move {
            let mut body = serde_json::Map::new();
            body.insert("service_at".to_string(), json!(service_at));
            match mode.as_str() {
                "__keep__"   => { /* omit groomer_id → backend keeps current */ },
                "__random__" => { body.insert("groomer_id".to_string(), Value::Null); },
                _ => {
                    // "__pick__": use the groomer from the selected slot
                    if let Ok(n) = picked.parse::<i64>() {
                        body.insert("groomer_id".to_string(), json!(n));
                    } else {
                        // Fallback: random
                        body.insert("groomer_id".to_string(), Value::Null);
                    }
                }
            }
            match api::put::<_, Value>(&format!("/appointments/{}/items/{}", appt_id, item_id), &Value::Object(body)).await {
                Ok(_) => {
                    msg.set("此筆已更新".to_string());
                    editing_item_id.set(None);
                    edit_item_slots.set(vec![]);
                    if let Ok(d) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                        detail_data.set(Some(d));
                    }
                    load();
                }
                Err(e) => msg.set(e),
            }
        });
    };

    // Modify lodging window (whole-appointment). Backend updates room lock + lodging item.
    let do_save_lodging = move |appt_id: i64| {
        let ci = edit_check_in_at.get();
        let co = edit_check_out_at.get();
        if ci.is_empty() || co.is_empty() {
            msg.set("請填寫入住與退房時間".to_string()); return;
        }
        spawn_local(async move {
            let body = json!({ "check_in_at": ci, "check_out_at": co });
            match api::put::<_, Value>(&format!("/appointments/{}", appt_id), &body).await {
                Ok(_) => {
                    msg.set("住宿時段已更新".to_string());
                    editing_lodging.set(false);
                    if let Ok(d) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                        detail_data.set(Some(d));
                    }
                    load();
                }
                Err(e) => msg.set(e),
            }
        });
    };

    let load_detail = move |appt_id: i64| {
        detail_id.set(Some(appt_id));
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                edit_pet_id.set(v["petId"].as_i64().unwrap_or(0));
                detail_data.set(Some(v));
            }
        });
    };

    // Cancel a single service item within a multi-time appointment.
    // Backend recalculates the appointment total and marks the whole appointment
    // as 已取消 if no items remain. 付款於服務完成後櫃檯收銀，故取消待服務項目不涉退款。
    let do_cancel_item = move |appt_id: i64, item_id: i64| {
        msg.set(String::new());
        spawn_local(async move {
            let body = json!({});
            match api::put::<_, Value>(&format!("/appointments/{}/items/{}/cancel", appt_id, item_id), &body).await {
                Ok(v) => {
                    let new_fee = v["newEstimatedFee"].as_i64().unwrap_or(0);
                    let cancelled = v["appointmentCancelled"].as_bool().unwrap_or(false);
                    if cancelled {
                        msg.set("此項目已取消，預約已無剩餘項目，整筆預約已取消。".to_string());
                    } else {
                        msg.set(format!("此項目已取消，本次預估應付金額已更新為 ${}（費用於服務完成後結算）。", new_fee));
                    }
                    // refresh both detail and list
                    if let Ok(d) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                        detail_data.set(Some(d));
                    }
                    load();
                }
                Err(e) => msg.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"我的預約"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            // 高優先級橫幅：有任何「待客戶確認」預約 → 顯眼提示，讓會員進頁即見。
            {move || {
                let pending = appointments.get().iter()
                    .filter(|a| a["status"].as_str() == Some("待客戶確認"))
                    .count();
                if pending > 0 {
                    view! {
                        <div class="alert-attention">
                            <span class="ms">"notification_important"</span>
                            {format!("您有 {} 筆預約待確認，請於下方列表點開查看並回覆。", pending)}
                        </div>
                    }.into_any()
                } else { view! { <span></span> }.into_any() }
            }}

            // Appointment detail panel — also hosts per-item modify forms
            {move || if let Some(detail) = detail_data.get() {
                let appt_no = detail["appointmentNo"].as_str().unwrap_or("").to_string();
                let status = detail["status"].as_str().unwrap_or("").to_string();
                let items = detail["serviceItems"].as_array().cloned().unwrap_or_default();
                let appt_id_for_panel = detail["id"].as_i64().unwrap_or(0);
                let appt_status = status.clone();
                let booking_type_for_panel = detail["bookingType"].as_str().unwrap_or("").to_string();
                // Derive lodging window as "YYYY-MM-DD" strings (empty if not combo / no lodging)
                let fmt_ymd = |ms: i64| {
                    if ms <= 0 { return String::new(); }
                    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
                    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month()+1, d.get_date())
                };
                let lodging_min_date = if booking_type_for_panel.contains("旅宿") {
                    fmt_ymd(detail["checkInAt"].as_i64().unwrap_or(0))
                } else { String::new() };
                let lodging_max_date = if booking_type_for_panel.contains("旅宿") {
                    fmt_ymd(detail["checkOutAt"].as_i64().unwrap_or(0))
                } else { String::new() };
                // Today's "YYYY-MM-DD" — used as floor when no lodging window applies
                let today_ymd = {
                    let now = js_sys::Date::new_0();
                    format!("{:04}-{:02}-{:02}", now.get_full_year(), now.get_month()+1, now.get_date())
                };
                view! {
                    <div class="card">
                        <div class="flex justify-between items-center mb-1">
                            <div class="card-title" style="margin-bottom:0">{format!("預約詳情 {}", appt_no)}</div>
                            <button class="btn btn-secondary btn-sm" on:click=move |_| { detail_id.set(None); detail_data.set(None); editing_item_id.set(None); editing_lodging.set(false); }>"關閉"</button>
                        </div>
                        <div class="status-flow">
                            {["待服務","進行中","服務完成_待交付","已完成"].iter().map(|s| {
                                let s = *s;
                                let node_cls = if s == status { "status-node current" }
                                    else if ["已完成","服務完成_待交付"].contains(&status.as_str()) && s != "已完成" { "status-node done" }
                                    else { "status-node pending" };
                                view! { <span class=node_cls>{s}</span> }
                            }).collect_view()}
                        </div>
                        {if appt_status == "待服務" {
                            view! {
                                <div class="alert alert-warning" style="font-size:0.85rem;margin-top:0.5rem">
                                    "注意：不可修改服務類型或寵物，若要更換請取消後重新預約。"
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        // FR-AD-07：「待客戶確認」面板：說明資源異動原因 + 自動改派結果 + 三個操作
                        {if appt_status == "待客戶確認" {
                            let reason_txt = detail["confirmRequiredReason"].as_str().unwrap_or("").to_string();
                            let snapshot_str = detail["reassignmentSnapshot"].as_str().unwrap_or("").to_string();
                            let snapshot: Value = serde_json::from_str(&snapshot_str).unwrap_or(Value::Null);
                            let auto_all = snapshot.get("autoReassignedAll").and_then(|x| x.as_bool()).unwrap_or(false);
                            let appt_id_act = appt_id_for_panel;
                            view! {
                                <div class="card" style="border-left:4px solid var(--coral);margin-top:0.5rem">
                                    <div class="card-title">"⚠️ 此預約需您確認"</div>
                                    <p style="font-size:0.9rem">{reason_txt}</p>
                                    {if auto_all {
                                        view! { <p style="font-size:0.85rem;color:var(--text-muted)">"系統已自動為您調整資源（房間 / 美容師）。若您接受，可按下方「接受新安排」；若不接受，可選擇取消（不收費）或聯繫櫃檯改期。"</p> }.into_any()
                                    } else {
                                        view! { <p style="font-size:0.85rem;color:var(--text-muted)">"系統暫時無法為您自動安排替代資源，請聯繫櫃檯改期，或直接取消（不收費）。"</p> }.into_any()
                                    }}
                                    <div class="alert alert-info" style="font-size:0.8rem;margin-top:0.5rem">
                                        "💡 改期請聯繫櫃檯協助；櫃檯也會於 24 小時內主動聯絡您。若距服務時間 24 小時內仍未回覆，系統將視同接受目前安排。"
                                    </div>
                                    <div class="flex gap-1" style="margin-top:0.8rem">
                                        {if auto_all {
                                            view! {
                                                <button class="btn btn-primary btn-sm"
                                                    on:click=move |_| {
                                                        spawn_local(async move {
                                                            let body = json!({});
                                                            if api::put::<_, Value>(&format!("/appointments/{}/confirm-accept", appt_id_act), &body).await.is_ok() {
                                                                // 重新讀取詳情 + 列表（讓 badge/橫幅同步去除「待確認」）
                                                                if let Ok(v) = api::get::<Value>(&format!("/appointments/{}", appt_id_act)).await {
                                                                    detail_data.set(Some(v));
                                                                }
                                                                load();
                                                            }
                                                        });
                                                    }>
                                                    "接受新安排"
                                                </button>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                        <button class="btn btn-outline btn-sm"
                                            on:click=move |_| {
                                                spawn_local(async move {
                                                    let body = json!({});
                                                    if api::put::<_, Value>(&format!("/appointments/{}/confirm-cancel", appt_id_act), &body).await.is_ok() {
                                                        if let Ok(v) = api::get::<Value>(&format!("/appointments/{}", appt_id_act)).await {
                                                            detail_data.set(Some(v));
                                                        }
                                                        load();
                                                    }
                                                });
                                            }>
                                            "取消預約"
                                        </button>
                                    </div>
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        <div class="section-title">"服務項目"</div>
                        {items.iter().map(|item| {
                            // Per-iteration clones of panel-scope strings so each move ||
                            // closure below captures its own copy instead of the outer binding.
                            let lodging_min_date = lodging_min_date.clone();
                            let lodging_max_date = lodging_max_date.clone();
                            let today_ymd = today_ymd.clone();
                            let item_id = item["id"].as_i64().unwrap_or(0);
                            let svc_name = item["serviceName"].as_str().unwrap_or("").to_string();
                            let item_status = item["itemStatus"].as_str()
                                .or_else(|| item["status"].as_str())
                                .unwrap_or("待服務").to_string();
                            let groomer = item["groomerName"].as_str().unwrap_or("未指派").to_string();
                            let start_at = item["startAt"].as_i64().unwrap_or(0);
                            let end_at   = item["endAt"].as_i64().unwrap_or(0);
                            let svc_type = item["serviceType"].as_str().unwrap_or("").to_string();
                            let svc_type_for_edit = svc_type.clone();
                            let svc_id_for_form = item["serviceId"].as_i64().unwrap_or(0);
                            let status_cls = match item_status.as_str() {
                                "已完成"  => "badge badge-green",
                                "進行中"  => "badge badge-yellow",
                                "已取消"  => "badge badge-gray",
                                _ => "badge badge-blue",
                            };
                            // Format a single millis timestamp into "YYYY-MM-DD HH:MM"
                            let fmt_dt = |ms: i64| -> String {
                                if ms <= 0 { return String::new(); }
                                let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
                                format!("{:04}-{:02}-{:02} {:02}:{:02}",
                                    d.get_full_year(), d.get_month()+1, d.get_date(),
                                    d.get_hours(), d.get_minutes())
                            };
                            // For 旅宿 items, show "入住 → 退房"; for 美容, just the start time.
                            let time_label = if svc_type == "旅宿" {
                                let ci = fmt_dt(start_at);
                                let co = fmt_dt(end_at);
                                if !ci.is_empty() && !co.is_empty() { format!("入住 {} → 退房 {}", ci, co) }
                                else if !ci.is_empty() { format!("入住 {}", ci) }
                                else { String::new() }
                            } else {
                                fmt_dt(start_at)
                            };
                            let can_act = item_status == "待服務" && appt_status == "待服務";
                            let can_modify_grooming = can_act && svc_type == "美容";
                            let can_modify_lodging  = can_act && svc_type == "旅宿";
                            let can_cancel_grooming = can_act && svc_type == "美容";
                            view! {
                                <div style="padding:0.5rem 0;border-bottom:1px solid #e2e8f0">
                                    <div class="flex justify-between items-center" style="gap:0.5rem">
                                        <div style="flex:1">
                                            <span style="font-weight:500">{svc_name}</span>
                                            {if !time_label.is_empty() {
                                                view! { <span class="text-muted" style="margin-left:0.5rem">{time_label}</span> }.into_any()
                                            } else { view! { <span></span> }.into_any() }}
                                            <span class="text-muted" style="margin-left:0.5rem">{format!("美容師：{}", groomer)}</span>
                                        </div>
                                        <span class=status_cls>{item_status.clone()}</span>
                                        <div class="flex gap-1">
                                            {if can_modify_grooming {
                                                let svc_id = item["serviceId"].as_i64().unwrap_or(0);
                                                let (date_initial, time_initial) = if start_at > 0 {
                                                    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(start_at as f64));
                                                    (
                                                        format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month()+1, d.get_date()),
                                                        format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
                                                    )
                                                } else { (String::new(), String::new()) };
                                                view! {
                                                    <button class="btn btn-warning btn-sm"
                                                        on:click=move |_| {
                                                            if editing_item_id.get() == Some(item_id) {
                                                                editing_item_id.set(None);
                                                                edit_item_slots.set(vec![]);
                                                            } else {
                                                                editing_item_id.set(Some(item_id));
                                                                edit_item_date.set(date_initial.clone());
                                                                edit_item_time.set(time_initial.clone());
                                                                edit_item_picked_groomer.set(String::new());
                                                                edit_item_groomer_mode.set("__keep__".to_string());
                                                                editing_lodging.set(false);
                                                                // Prefetch slots for the original date
                                                                load_edit_slots(svc_id);
                                                            }
                                                        }>
                                                        {move || if editing_item_id.get() == Some(item_id) { "取消" } else { "修改" }}
                                                    </button>
                                                }.into_any()
                                            } else if can_modify_lodging {
                                                let ci_initial = {
                                                    let ci = detail["checkInAt"].as_i64().unwrap_or(0);
                                                    if ci > 0 {
                                                        let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ci as f64));
                                                        format!("{:04}-{:02}-{:02}T{:02}:{:02}",
                                                            d.get_full_year(), d.get_month()+1, d.get_date(),
                                                            d.get_hours(), d.get_minutes())
                                                    } else { String::new() }
                                                };
                                                let co_initial = {
                                                    let co = detail["checkOutAt"].as_i64().unwrap_or(0);
                                                    if co > 0 {
                                                        let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(co as f64));
                                                        format!("{:04}-{:02}-{:02}T{:02}:{:02}",
                                                            d.get_full_year(), d.get_month()+1, d.get_date(),
                                                            d.get_hours(), d.get_minutes())
                                                    } else { String::new() }
                                                };
                                                view! {
                                                    <button class="btn btn-warning btn-sm"
                                                        on:click=move |_| {
                                                            if editing_lodging.get() {
                                                                editing_lodging.set(false);
                                                            } else {
                                                                editing_lodging.set(true);
                                                                edit_check_in_at.set(ci_initial.clone());
                                                                edit_check_out_at.set(co_initial.clone());
                                                                editing_item_id.set(None);
                                                            }
                                                        }>
                                                        {move || if editing_lodging.get() { "取消" } else { "修改" }}
                                                    </button>
                                                }.into_any()
                                            } else { view! { <span></span> }.into_any() }}
                                            {if can_cancel_grooming {
                                                view! {
                                                    <button class="btn btn-danger btn-sm"
                                                        on:click=move |_| do_cancel_item(appt_id_for_panel, item_id)>
                                                        "取消此項"
                                                    </button>
                                                }.into_any()
                                            } else { view! { <span></span> }.into_any() }}
                                        </div>
                                    </div>

                                    // ── inline edit form (grooming): date + slot-button picker ──
                                    {move || if can_modify_grooming && editing_item_id.get() == Some(item_id) {
                                        view! {
                                            <div style="margin-top:0.5rem;padding:0.6rem;background:#fffbeb;border-radius:6px">
                                                <div class="form-group">
                                                    <label>"新的服務日期"</label>
                                                    {
                                                        // min = max(today, lodging_min); max = lodging_max (if any).
                                                        // (lodging_min/max are empty strings for non-combo bookings.)
                                                        let lmin = lodging_min_date.clone();
                                                        let lmax = lodging_max_date.clone();
                                                        let date_min = if !lmin.is_empty() && lmin.as_str() > today_ymd.as_str() { lmin } else { today_ymd.clone() };
                                                        let hint = if !lmax.is_empty() {
                                                            format!("可選範圍：{} ~ {}（住宿區間內）", date_min, lmax)
                                                        } else {
                                                            format!("可選範圍：{} 之後", date_min)
                                                        };
                                                        let max_val = if lmax.is_empty() { String::new() } else { lmax.clone() };
                                                        view! {
                                                            <input type="date"
                                                                prop:value=move || edit_item_date.get()
                                                                min=date_min.clone()
                                                                max=max_val
                                                                on:input=move |e| {
                                                                    edit_item_date.set(event_target_value(&e));
                                                                    edit_item_time.set(String::new());
                                                                    edit_item_picked_groomer.set(String::new());
                                                                    load_edit_slots(svc_id_for_form);
                                                                } />
                                                            <div class="text-muted" style="font-size:0.78rem;margin-top:0.25rem">{hint}</div>
                                                        }
                                                    }
                                                </div>
                                                // Slot picker (groomer-aware) — show all bookable / buffer / booked
                                                {move || {
                                                    let slots = edit_item_slots.get();
                                                    if edit_item_date.get().is_empty() {
                                                        return view! { <div class="text-muted" style="font-size:0.8rem">"請先選擇日期"</div> }.into_any();
                                                    }
                                                    if slots.is_empty() {
                                                        return view! { <div class="alert alert-error" style="font-size:0.85rem">"此日期無可用時段，請改選其他日期"</div> }.into_any();
                                                    }
                                                    view! {
                                                        <div class="form-group">
                                                            <label>"可用時段"</label>
                                                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem;margin-top:0.3rem">
                                                                {slots.into_iter().map(|s| {
                                                                    let start = s["slotStart"].as_str().unwrap_or("").to_string();
                                                                    let end   = s["slotEnd"].as_str().unwrap_or("").to_string();
                                                                    let slot_type = s["type"].as_str().unwrap_or("bookable").to_string();
                                                                    let slot_gid = s["groomerId"].as_i64().unwrap_or(0).to_string();
                                                                    let groomer_name = s["groomerName"].as_str().unwrap_or("").to_string();
                                                                    let label = format!("{}–{}", start, end);
                                                                    match slot_type.as_str() {
                                                                        "buffer" => view! { <span class="slot-buffer" title="消毒清潔時間">{label}</span> }.into_any(),
                                                                        "booked" => view! { <button class="btn btn-sm slot-booked" disabled=true title="此時段已被預約">{label}</button> }.into_any(),
                                                                        "pet_conflict" => {
                                                                            let reason = s["conflictReason"].as_str().unwrap_or("與其他服務時間衝突").to_string();
                                                                            view! { <button class="btn btn-sm slot-pet-conflict" disabled=true title=reason>{label}</button> }.into_any()
                                                                        },
                                                                        _ => {
                                                                            let st_c = start.clone();
                                                                            let gid_c = slot_gid.clone();
                                                                            let label2 = format!("{} · {}", label, groomer_name);
                                                                            view! {
                                                                                <button
                                                                                    class=move || {
                                                                                        if edit_item_time.get() == st_c && edit_item_picked_groomer.get() == gid_c {
                                                                                            "btn btn-sm btn-primary"
                                                                                        } else { "btn btn-sm" }
                                                                                    }
                                                                                    on:click={
                                                                                        let st = start.clone();
                                                                                        let gid = slot_gid.clone();
                                                                                        move |_| {
                                                                                            edit_item_time.set(st.clone());
                                                                                            edit_item_picked_groomer.set(gid.clone());
                                                                                            // Picking a specific slot defaults groomer mode to "use this slot's groomer"
                                                                                            edit_item_groomer_mode.set("__pick__".to_string());
                                                                                        }
                                                                                    }>{label2}</button>
                                                                            }.into_any()
                                                                        }
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                            <div style="display:flex;gap:1rem;margin-top:0.6rem;font-size:0.78rem;color:var(--text-soft);flex-wrap:wrap">
                                                                <span><span class="slot-legend slot-legend-avail"></span>"可預約"</span>
                                                                <span><span class="slot-legend slot-legend-booked"></span>"已預約"</span>
                                                                <span><span class="slot-legend slot-legend-pet-conflict"></span>"衝突"</span>
                                                                <span><span class="slot-legend slot-legend-buffer"></span>"消毒清潔"</span>
                                                            </div>
                                                        </div>
                                                    }.into_any()
                                                }}
                                                <div class="form-group">
                                                    <label>"美容師指派方式"</label>
                                                    <div style="display:flex;gap:0.5rem;flex-wrap:wrap">
                                                        <label style="display:flex;align-items:center;gap:0.3rem">
                                                            <input type="radio" name=format!("groomer_mode_{}", item_id)
                                                                prop:checked=move || edit_item_groomer_mode.get() == "__pick__"
                                                                on:change=move |_| edit_item_groomer_mode.set("__pick__".to_string()) />
                                                            "使用所選時段的美容師"
                                                        </label>
                                                        <label style="display:flex;align-items:center;gap:0.3rem">
                                                            <input type="radio" name=format!("groomer_mode_{}", item_id)
                                                                prop:checked=move || edit_item_groomer_mode.get() == "__keep__"
                                                                on:change=move |_| edit_item_groomer_mode.set("__keep__".to_string()) />
                                                            "保留原本美容師"
                                                        </label>
                                                        <label style="display:flex;align-items:center;gap:0.3rem">
                                                            <input type="radio" name=format!("groomer_mode_{}", item_id)
                                                                prop:checked=move || edit_item_groomer_mode.get() == "__random__"
                                                                on:change=move |_| edit_item_groomer_mode.set("__random__".to_string()) />
                                                            "隨機重新分配"
                                                        </label>
                                                    </div>
                                                </div>
                                                <button class="btn btn-success btn-sm"
                                                    on:click=move |_| do_save_item(appt_id_for_panel, item_id)>
                                                    "儲存此項"
                                                </button>
                                            </div>
                                        }.into_any()
                                    } else { view! { <span></span> }.into_any() }}

                                    // ── inline edit form (lodging) ──
                                    {move || if can_modify_lodging && editing_lodging.get() {
                                        view! {
                                            <div style="margin-top:0.5rem;padding:0.5rem;background:#fffbeb;border-radius:6px">
                                                <div class="form-group">
                                                    <label>"入住時間"</label>
                                                    <input type="datetime-local"
                                                        prop:value=move || edit_check_in_at.get()
                                                        on:input=move |e| edit_check_in_at.set(event_target_value(&e)) />
                                                </div>
                                                <div class="form-group">
                                                    <label>"退房時間"</label>
                                                    <input type="datetime-local"
                                                        prop:value=move || edit_check_out_at.get()
                                                        on:input=move |e| edit_check_out_at.set(event_target_value(&e)) />
                                                </div>
                                                <button class="btn btn-success btn-sm"
                                                    on:click=move |_| do_save_lodging(appt_id_for_panel)>
                                                    "儲存住宿時段"
                                                </button>
                                            </div>
                                        }.into_any()
                                    } else { view! { <span></span> }.into_any() }}
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            <div class="table-container">
                <table>
                    <thead><tr>
                        <th>"預約編號"</th><th>"寵物"</th><th>"類型"</th>
                        <th>"預約時間"</th><th>"預估費用"</th><th>"狀態"</th><th>"操作"</th>
                    </tr></thead>
                    <tbody>
                        {move || appointments.get().iter().map(|a| {
                            let id = a["id"].as_i64().unwrap_or(0);
                            let appt_no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                            let pet_name = a["petName"].as_str().unwrap_or("").to_string();
                            let btype = a["bookingType"].as_str().unwrap_or("").to_string();
                            // 時間欄位在後端是 BIGINT(毫秒)，序列化為數字，須用 as_i64 讀取
                            let service_at = a["serviceAt"].as_i64().unwrap_or(0);
                            let check_in_at = a["checkInAt"].as_i64().unwrap_or(0);
                            let check_out_at = a["checkOutAt"].as_i64().unwrap_or(0);
                            // 美容顯示服務時刻；旅宿顯示入住~退房區間
                            let time_display = if service_at > 0 {
                                fmt_consultation_ts(service_at)
                            } else if check_in_at > 0 {
                                let ci = fmt_consultation_ts(check_in_at);
                                if check_out_at > 0 {
                                    format!("{} ~ {}", ci, fmt_consultation_ts(check_out_at))
                                } else { ci }
                            } else {
                                "—".to_string()
                            };
                            let status = a["status"].as_str().unwrap_or("").to_string();
                            let estimated_fee = a["estimatedFee"].as_i64();
                            let can_modify = status == "待服務";
                            let status_cls = status_badge_class(&status);
                            view! {
                                <tr>
                                    <td>
                                        <span style="cursor:pointer;color:#4299e1;text-decoration:underline"
                                            on:click=move |_| load_detail(id)>{appt_no}</span>
                                    </td>
                                    <td>{pet_name}</td>
                                    <td>{booking_type_label(&btype)}</td>
                                    <td>{time_display}</td>
                                    <td>{estimated_fee.map(|f| format!("${}", f)).unwrap_or_default()}</td>
                                    <td><span class=status_cls>{status_display_label(&status).to_string()}</span></td>
                                    <td>
                                        <div class="flex gap-1">
                                            {if can_modify {
                                                view! {
                                                    <button class="btn btn-warning btn-sm"
                                                        on:click=move |_| {
                                                            // Open detail panel which now hosts per-item edit forms.
                                                            // (Modifying booking_type / pet is not supported — cancel and re-book instead.)
                                                            editing_item_id.set(None);
                                                            editing_lodging.set(false);
                                                            load_detail(id);
                                                        }>"修改"</button>
                                                    <button class="btn btn-danger btn-sm"
                                                        on:click=move |_| do_cancel(id)>"取消"</button>
                                                }.into_any()
                                            } else { view! { <span>"-"</span> }.into_any() }}
                                        </div>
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

const DRAFT_KEY: &str = "appointment_draft";

// pet_emoji 已淘汰：請改用 pet_visual::breed_image(pet_type, breed) 取得圖片路徑。

/// Feature: 預約草稿暫存 / 多步驟預約流程
/// Rule: 未送出的預約資料在同次登入 session 中保留
/// Rule: 預約草稿在 session 結束後不保留
#[component]
pub fn NewAppointment(
    user: RwSignal<Option<CurrentUser>>,
    active_page: RwSignal<String>,
    /// 前台代客模式：Some(member_id) 代某會員建立預約（載入該會員寵物、送出帶 member_id、
    /// 不使用草稿與 URL 同步）。會員自己預約時為 None，行為完全不變。
    #[prop(optional)] for_member: Option<i64>,
) -> impl IntoView {
    // 是否為前台代客模式
    let fd_member_id: Option<i64> = for_member.filter(|&m| m > 0);
    let is_fd_mode = fd_member_id.is_some();
    // ── step: "service" | "pet" | "date" | "items" | "confirm" | "done"
    // Highest step the current draft makes reachable. Used both for the
    // first paint *and* whenever the user navigates back/forward — a URL
    // requesting a step the draft can't support is clamped down to this.
    let max_reachable_step = || {
        let d = SessionStorage::get::<Value>(DRAFT_KEY).ok();
        let has_type = d.as_ref().and_then(|d| d["bookingType"].as_str()).unwrap_or("").len() > 0;
        // 支援新版 petIds 多寵物草稿；fallback 到舊版 petId
        let has_pet  = d.as_ref().and_then(|d| d["petIds"].as_array()).map(|a| !a.is_empty()).unwrap_or(false)
            || d.as_ref().and_then(|d| d["petId"].as_str()).unwrap_or("").len() > 0;
        let has_items = d.as_ref().and_then(|d| d["serviceIds"].as_array()).map(|a| !a.is_empty()).unwrap_or(false);
        let grooming_filled = d.as_ref().and_then(|d| d["groomingItems"].as_array())
            .map(|a| !a.is_empty() && a.iter().all(|g|
                g["date"].as_str().unwrap_or("").len() > 0
                && g["time"].as_str().unwrap_or("").len() > 0))
            .unwrap_or(false);
        let has_ci   = d.as_ref().and_then(|d| d["checkInAt"].as_str()).unwrap_or("").len() > 0;
        let has_co   = d.as_ref().and_then(|d| d["checkOutAt"].as_str()).unwrap_or("").len() > 0;
        let bt = d.as_ref().and_then(|d| d["bookingType"].as_str()).unwrap_or("");
        let need_grooming = bt.contains("美容");
        let need_lodging = bt.contains("旅宿");
        let date_done = (!need_grooming || grooming_filled) && (!need_lodging || (has_ci && has_co));
        if has_items && has_pet && has_type && date_done { "confirm" }
        else if has_items && has_pet && has_type { "date" }
        else if has_pet && has_type { "items" }
        else if has_type { "pet" }
        else { "service" }
    };
    fn step_rank(s: &str) -> u8 {
        match s { "service" => 1, "pet" => 2, "items" => 3, "date" => 4, "confirm" => 5, "done" => 6, _ => 0 }
    }
    fn clamp_step(requested: &str, ceiling: &str) -> String {
        // "done" can only be reached via successful submit — never trust the URL on it.
        if requested == "done" { return ceiling.to_string(); }
        if step_rank(requested) == 0 { return ceiling.to_string(); }
        if step_rank(requested) > step_rank(ceiling) { ceiling.to_string() }
        else { requested.to_string() }
    }

    let location = use_location();
    let navigate = use_navigate();

    // First paint: prefer step from URL query, but clamp to what the draft supports.
    // 前台代客模式不用草稿/URL，一律從第一步「service」開始。
    let initial_step = if is_fd_mode {
        "service".to_string()
    } else {
        let ceiling = max_reachable_step();
        let url_step = location.query.get_untracked().get("step").map(|v| v.to_string());
        match url_step {
            Some(s) => clamp_step(&s, ceiling),
            None => ceiling.to_string(),
        }
    };
    let step = RwSignal::new(initial_step.clone());

    // Reflect the resolved initial step back into the URL so the URL→step
    // effect below doesn't fight us on first run. Use replaceState so we don't
    // leave an extra entry on the back stack.
    {
        let cur_url_step = location.query.get_untracked().get("step").map(|v| v.to_string());
        let want = if initial_step == "service" { None } else { Some(initial_step.clone()) };
        if cur_url_step != want {
            let query = if let Some(ref s) = want { format!("?step={}", s) } else { String::new() };
            let url = format!("/dashboard/new_appointment{}", query);
            let opts = NavigateOptions { replace: true, scroll: false, ..Default::default() };
            (navigate.clone())(&url, opts);
        }
    }

    // Guard against feedback loops: when popstate-driven sync sets `step`, we
    // don't want the step→URL effect to immediately push a duplicate entry.
    let syncing_from_url = RwSignal::new(false);

    let pets: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let services_list: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let available_slots: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());
    let loading = RwSignal::new(false);

    // ── calendar state ───────────────────────────────────────────────────────
    let now_js = js_sys::Date::new_0();
    let cal_year  = RwSignal::new(now_js.get_full_year() as i32);
    let cal_month = RwSignal::new(now_js.get_month() as i32 + 1); // 1-based
    // Map<date_str, status>: "available" | "no_slots" | "no_resource" | "past"
    let date_status: RwSignal<std::collections::HashMap<String, String>> = RwSignal::new(std::collections::HashMap::new());

    // lodging date/time selection state (also restored from draft below)
    let check_in_date  = RwSignal::new(String::new());
    let check_in_time  = RwSignal::new(String::new());
    let check_out_date = RwSignal::new(String::new());
    let check_out_time = RwSignal::new(String::new());
    // boolean flags that flip once — avoid re-rendering grooming calendar on every time-button click
    let check_in_time_set  = RwSignal::new(false);
    let check_out_time_set = RwSignal::new(false);
    // (draft restore for date/time/flags happens after `draft` is bound below)

    // lodging calendar navigation state
    let ci_cal_year  = RwSignal::new(now_js.get_full_year() as i32);
    let ci_cal_month = RwSignal::new(now_js.get_month() as i32 + 1);
    let co_cal_year  = RwSignal::new(now_js.get_full_year() as i32);
    let co_cal_month = RwSignal::new(now_js.get_month() as i32 + 1);
    // 旅宿房間可用性：date_str → "available" | "no_resource" | "past"
    // 由 /services/lodging-dates 載入，讓入住日曆把客滿/公休/維修日 disable。
    let lodging_date_status: RwSignal<std::collections::HashMap<String, String>> =
        RwSignal::new(std::collections::HashMap::new());

    // ── core form state ─────────────────────────────────────────────────────
    let draft = SessionStorage::get::<Value>(DRAFT_KEY).ok();
    let booking_type = RwSignal::new(
        draft.as_ref().and_then(|d| d["bookingType"].as_str()).unwrap_or("").to_string()
    );
    let selected_pet_id = RwSignal::new(
        draft.as_ref().and_then(|d| d["petId"].as_str()).unwrap_or("").to_string()
    );
    // 多寵物預約：同類型可一次選多隻，送出時拆成多筆預約。
    // selected_pet_id 永遠是這個 Vec 的第一個（也是 service/slot 載入所用的主寵物）。
    let selected_pet_ids: RwSignal<Vec<String>> = RwSignal::new(
        draft.as_ref().and_then(|d| d["petIds"].as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_else(|| {
                let p = draft.as_ref().and_then(|d| d["petId"].as_str()).unwrap_or("");
                if p.is_empty() { vec![] } else { vec![p.to_string()] }
            })
    );
    let selected_date = RwSignal::new(
        draft.as_ref().and_then(|d| d["date"].as_str()).unwrap_or("").to_string()
    );
    // "" = 隨機分配，否則為美容師 ID 字串
    let selected_groomer_id = RwSignal::new(
        draft.as_ref().and_then(|d| d["groomerId"].as_str()).unwrap_or("").to_string()
    );
    let service_at = RwSignal::new(
        draft.as_ref().and_then(|d| d["serviceAt"].as_str()).unwrap_or("").to_string()
    );
    let check_in_at = RwSignal::new(
        draft.as_ref().and_then(|d| d["checkInAt"].as_str()).unwrap_or("").to_string()
    );
    let check_out_at = RwSignal::new(
        draft.as_ref().and_then(|d| d["checkOutAt"].as_str()).unwrap_or("").to_string()
    );
    let selected_service_items: RwSignal<Vec<i64>> = RwSignal::new(
        draft.as_ref().and_then(|d| d["serviceIds"].as_array())
            .map(|a| a.iter().filter_map(|v| v.as_i64()).collect())
            .unwrap_or_default()
    );
    // Multi-time grooming items: each row = one grooming service occurrence.
    // (service_id, service_at "YYYY-MM-DDTHH:MM", groomer_id "" = random, date, time, slots loaded, calendar year/month)
    // Stored as JSON arrays in draft.
    let grooming_items: RwSignal<Vec<GroomingItem>> = RwSignal::new(
        draft.as_ref().and_then(|d| d["groomingItems"].as_array())
            .map(|a| a.iter().filter_map(GroomingItem::from_json).collect())
            .unwrap_or_default()
    );
    let notes = RwSignal::new(
        draft.as_ref().and_then(|d| d["notes"].as_str()).unwrap_or("").to_string()
    );
    let had_draft = draft.as_ref().map(|d| d["bookingType"].as_str().unwrap_or("").len() > 0).unwrap_or(false);

    // 多寵物預排：副寵物 pet_id → 該寵物的 grooming items（已依規則排好）。
    // 旅宿時間直接共用 check_in_at / check_out_at，不另存。
    // 排不到時 GroomingItem.time 留空字串並在 UI 上標紅。
    let pet_plans: RwSignal<std::collections::HashMap<String, Vec<GroomingItem>>> =
        RwSignal::new(std::collections::HashMap::new());
    // 排程計算中 / 是否需要顯示排程載入提示
    let plans_loading = RwSignal::new(false);

    // Restore date/time signals from draft (checkInAt = "YYYY-MM-DDTHH:MM")
    if let Some(ref d) = draft {
        if let Some(ci) = d["checkInAt"].as_str().filter(|s| s.len() >= 16) {
            let parts: Vec<&str> = ci.splitn(2, 'T').collect();
            check_in_date.set(parts[0].to_string());
            check_in_time.set(parts.get(1).unwrap_or(&"").to_string());
            check_in_time_set.set(true);
        }
        if let Some(co) = d["checkOutAt"].as_str().filter(|s| s.len() >= 16) {
            let parts: Vec<&str> = co.splitn(2, 'T').collect();
            check_out_date.set(parts[0].to_string());
            check_out_time.set(parts.get(1).unwrap_or(&"").to_string());
            check_out_time_set.set(true);
        }
    }

    // ── bottom sheet: "add_pet" | "switch_pet" | "diff_species_confirm" | "adjust" | ""
    let sheet = RwSignal::new("".to_string());
    // pending new pet (type) when species differs
    let pending_new_pet_id = RwSignal::new("".to_string());

    // 調整某隻寵物某筆 row 用：目標 pet_id（空字串 = 主寵物）+ row 索引
    let adjust_pet_id: RwSignal<String> = RwSignal::new(String::new());
    let adjust_row_idx: RwSignal<usize> = RwSignal::new(0);
    let adjust_date: RwSignal<String> = RwSignal::new(String::new());
    let adjust_groomer_id: RwSignal<String> = RwSignal::new(String::new());
    let adjust_time: RwSignal<String> = RwSignal::new(String::new());
    let adjust_slots: RwSignal<Vec<Value>> = RwSignal::new(vec![]);

    // ── quick-add pet fields (bottom sheet) ─────────────────────────────────
    let qs_name = RwSignal::new(String::new());
    let qs_type = RwSignal::new("狗".to_string());
    let qs_breed = RwSignal::new(String::new());
    let qs_age = RwSignal::new(String::new());
    let qs_error = RwSignal::new(String::new());

    let save_draft = move || {
        // 前台代客模式不使用草稿（避免污染前台人員自己的 session）
        if is_fd_mode { return; }
        let date_str = selected_date.get();
        let gitems: Vec<Value> = grooming_items.get().iter().map(|g| g.to_json()).collect();
        let draft_val = json!({
            "bookingType": booking_type.get(),
            "petId": selected_pet_id.get(),
            "petIds": selected_pet_ids.get(),
            "date": date_str,
            "groomerId": selected_groomer_id.get(),
            "serviceAt": service_at.get(),
            "checkInAt": check_in_at.get(),
            "checkOutAt": check_out_at.get(),
            "serviceIds": selected_service_items.get(),
            "groomingItems": gitems,
            "notes": notes.get(),
        });
        let _ = SessionStorage::set(DRAFT_KEY, &draft_val);
    };

    // ── initial data load ────────────────────────────────────────────────────
    spawn_local(async move {
        // 前台代客：載入目標會員的寵物；會員自己：載入自己的寵物
        let url = match fd_member_id {
            Some(mid) => format!("/pets?member_id={}", mid),
            None => "/pets".to_string(),
        };
        if let Ok(v) = api::get::<Value>(&url).await {
            let list = v.as_array().cloned().unwrap_or_default();
            pets.set(list);
        }
    });

    let load_service_items = move || {
        let pet_id = selected_pet_id.get();
        if pet_id.is_empty() { return; }
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/services/available?pet_id={}", pet_id)).await {
                let svcs = v["services"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default();
                services_list.set(svcs);
            }
        });
    };

    // Restore services if draft had a pet
    if !selected_pet_id.get_untracked().is_empty() {
        load_service_items();
    }

    let load_slots = move |date: &str, pet_id: &str, ci: &str, co: &str| {
        if pet_id.is_empty() || date.len() < 10 { return; }
        let mut url = format!("/services/available-slots?pet_id={}&date={}", pet_id, &date[..10]);
        if !ci.is_empty() && !co.is_empty() {
            url.push_str(&format!("&check_in_at={}&check_out_at={}", ci, co));
        }
        // Pass selected service IDs so backend uses the correct slot duration
        let svc_ids = selected_service_items.get();
        if !svc_ids.is_empty() {
            let ids_str = svc_ids.iter().map(|id| id.to_string()).collect::<Vec<_>>().join(",");
            url.push_str(&format!("&service_ids={}", ids_str));
        }
        available_slots.set(vec![]); // clear while loading
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let slots = v["slots"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default();
                available_slots.set(slots);
            }
        });
    };

    // Fetch the per-row date_status map for the row's current cal_year/cal_month.
    // Each row uses its own service_id, so available-dates may differ per row.
    let load_date_status_for_item = move |idx: usize| {
        let items_snap = grooming_items.get_untracked();
        let item = match items_snap.get(idx) { Some(i) => i.clone(), None => return };
        let pet_id = selected_pet_id.get_untracked();
        if pet_id.is_empty() { return; }
        let url = format!("/services/available-dates?pet_id={}&year={}&month={}&service_id={}",
            pet_id, item.cal_year, item.cal_month, item.service_id);
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let mut map = std::collections::HashMap::new();
                if let Some(days) = v["days"].as_array() {
                    for d in days {
                        if let (Some(date), Some(status)) = (d["date"].as_str(), d["status"].as_str()) {
                            map.insert(date.to_string(), status.to_string());
                        }
                    }
                }
                grooming_items.update(|items| {
                    if let Some(it) = items.get_mut(idx) { it.date_status = map; }
                });
            }
        });
    };

    // Fetch slots for one grooming row. service_id is passed alone (not all selected services)
    // because each row's duration is independent.
    let load_slots_for_item = move |idx: usize| {
        let items_snapshot = grooming_items.get();
        let item = match items_snapshot.get(idx) { Some(i) => i.clone(), None => return };
        let pet_id = selected_pet_id.get_untracked();
        if pet_id.is_empty() || item.date.len() < 10 { return; }
        let ci = check_in_at.get_untracked();
        let co = check_out_at.get_untracked();
        let mut url = format!("/services/available-slots?pet_id={}&date={}&service_ids={}",
            pet_id, &item.date[..10], item.service_id);
        if !ci.is_empty() && !co.is_empty() {
            url.push_str(&format!("&check_in_at={}&check_out_at={}", ci, co));
        }
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let slots = v["slots"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default();
                grooming_items.update(|items| {
                    if let Some(it) = items.get_mut(idx) { it.slots = slots; }
                });
            }
        });
    };

    // Restore per-item slots and date_status for any grooming rows in the draft
    {
        let n = grooming_items.get_untracked().len();
        for i in 0..n {
            load_date_status_for_item(i);
            load_slots_for_item(i);
        }
    }

    // Restore slots if draft had date + pet (needed when resuming at date/items/confirm step)
    {
        let d = selected_date.get_untracked();
        let p = selected_pet_id.get_untracked();
        let ci = check_in_at.get_untracked();
        let co = check_out_at.get_untracked();
        if !d.is_empty() && !p.is_empty() {
            load_slots(&d, &p, &ci, &co);
        }
    }

    let load_date_status = move |pet_id: &str, year: i32, month: i32| {
        if pet_id.is_empty() { return; }
        let url = format!("/services/available-dates?pet_id={}&year={}&month={}", pet_id, year, month);
        date_status.set(std::collections::HashMap::new());
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let mut map = std::collections::HashMap::new();
                if let Some(days) = v["days"].as_array() {
                    for d in days {
                        if let (Some(date), Some(status)) = (d["date"].as_str(), d["status"].as_str()) {
                            map.insert(date.to_string(), status.to_string());
                        }
                    }
                }
                date_status.set(map);
            }
        });
    };

    // 載入旅宿入住日曆的房間可用性（主寵物類型，指定年月）。
    let load_lodging_dates = move |year: i32, month: i32| {
        let pet_id = selected_pet_id.get_untracked();
        if pet_id.is_empty() { return; }
        let url = format!("/services/lodging-dates?pet_id={}&year={}&month={}", pet_id, year, month);
        lodging_date_status.set(std::collections::HashMap::new());
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let mut map = std::collections::HashMap::new();
                if let Some(days) = v["days"].as_array() {
                    for d in days {
                        if let (Some(date), Some(status)) = (d["date"].as_str(), d["status"].as_str()) {
                            map.insert(date.to_string(), status.to_string());
                        }
                    }
                }
                lodging_date_status.set(map);
            }
        });
    };

    // Strip "@groomerId" suffix from service_at for display
    let fmt_service_at = move || {
        let sa = service_at.get();
        sa.split('@').next().unwrap_or(&sa).to_string()
    };

    // Number of lodging nights between check-in and check-out dates.
    // Returns 1 minimum when both dates are set, 0 when not.
    fn parse_ymd(s: &str) -> Option<(u32, i32, i32)> {
        let p: Vec<&str> = s.get(..10)?.split('-').collect();
        if p.len() != 3 { return None; }
        Some((p[0].parse().ok()?, p[1].parse::<i32>().ok()? - 1, p[2].parse().ok()?))
    }
    let lodging_nights = move || -> i64 {
        let ci = check_in_at.get();
        let co = check_out_at.get();
        let (cy, cm, cd) = match parse_ymd(&ci) { Some(t) => t, None => return 0 };
        let (oy, om, od) = match parse_ymd(&co) { Some(t) => t, None => return 0 };
        let cid = js_sys::Date::new_with_year_month_day(cy, cm, cd);
        let cod = js_sys::Date::new_with_year_month_day(oy, om, od);
        let diff_days = ((cod.get_time() - cid.get_time()) / 86_400_000.0).round() as i64;
        diff_days.max(1)
    };

    let total_fee = move || {
        let svcs = services_list.get();
        let sel = selected_service_items.get();
        let gitems = grooming_items.get();
        let pet_count = selected_pet_ids.get().len().max(1) as i64;
        let nights = lodging_nights();
        let lodging_fee: i64 = svcs.iter()
            .filter(|s| sel.contains(&s["id"].as_i64().unwrap_or(-1))
                && s["serviceType"].as_str() == Some("旅宿"))
            .map(|s| s["price"].as_i64().unwrap_or(0) * nights.max(1))
            .sum();
        let grooming_fee: i64 = gitems.iter().map(|it| {
            svcs.iter().find(|s| s["id"].as_i64() == Some(it.service_id))
                .and_then(|s| s["price"].as_i64()).unwrap_or(0)
        }).sum();
        // 多寵物：總費用 = 單寵物費用 × 寵物數
        (lodging_fee + grooming_fee) * pet_count
    };

    let toggle_service_item = move |id: i64| {
        let mut sel = selected_service_items.get();
        if sel.contains(&id) { sel.retain(|&x| x != id); } else { sel.push(id); }
        selected_service_items.set(sel);
        save_draft();
        // Reload slots with updated service list so slot duration reflects current selection
        let d = selected_date.get();
        let pid = selected_pet_id.get();
        let ci = check_in_at.get();
        let co = check_out_at.get();
        if !d.is_empty() && !pid.is_empty() {
            service_at.set(String::new());
            load_slots(&d, &pid, &ci, &co);
        }
    };

    // Toggle a grooming service in STEP 3 (checkbox). Maintains both
    // selected_service_items (UI checked state) AND grooming_items (one row per occurrence).
    // When unchecking, removes ALL rows referencing that service_id.
    // When checking, appends ONE blank row for that service (user can add more via STEP 4's + button).
    let toggle_grooming_service = move |id: i64| {
        let mut sel = selected_service_items.get();
        let was_checked = sel.contains(&id);
        if was_checked {
            sel.retain(|&x| x != id);
            selected_service_items.set(sel);
            grooming_items.update(|items| items.retain(|it| it.service_id != id));
        } else {
            sel.push(id);
            selected_service_items.set(sel);
            let new_idx = grooming_items.get_untracked().len();
            // 純美容 + 已有 row 有日期 → 新 row 預填同一天
            let lock_date = if booking_type.get_untracked() == "美容" {
                grooming_items.get_untracked().iter()
                    .find_map(|r| if r.date.is_empty() { None } else { Some(r.date.clone()) })
            } else { None };
            grooming_items.update(|items| {
                let mut item = GroomingItem::new(id);
                if let Some(d) = lock_date.clone() {
                    item.date = d.clone();
                    if let (Ok(y), Ok(m)) = (d[..4].parse::<i32>(), d[5..7].parse::<i32>()) {
                        item.cal_year = y;
                        item.cal_month = m;
                    }
                }
                items.push(item);
            });
            load_date_status_for_item(new_idx);
            if lock_date.is_some() {
                load_slots_for_item(new_idx);
            }
        }
        save_draft();
    };

    // STEP 4: add another row for an existing grooming service (used by "+ 增加美容時段" button)
    let add_grooming_row = move |id: i64| {
        let new_idx = grooming_items.get_untracked().len();
        // 純美容預約：新 row 預先套用第一筆 row 的日期（強制同一天）
        let lock_date = if booking_type.get_untracked() == "美容" {
            grooming_items.get_untracked().first().map(|r| r.date.clone()).filter(|d| !d.is_empty())
        } else { None };
        grooming_items.update(|items| {
            let mut item = GroomingItem::new(id);
            if let Some(d) = lock_date.clone() {
                item.date = d.clone();
                // 把月曆 viewport 對到該日期所在月份
                if let (Ok(y), Ok(m)) = (d[..4].parse::<i32>(), d[5..7].parse::<i32>()) {
                    item.cal_year = y;
                    item.cal_month = m;
                }
            }
            items.push(item);
        });
        load_date_status_for_item(new_idx);
        if lock_date.is_some() {
            // 已預填日期 → 直接載 slots，省一步點擊
            load_slots_for_item(new_idx);
        }
        save_draft();
    };

    // STEP 4: remove a row by index. If it was the last row of that service_id,
    // also uncheck the service in selected_service_items.
    let remove_grooming_row = move |idx: usize| {
        let removed_sid = grooming_items.get_untracked().get(idx).map(|it| it.service_id);
        grooming_items.update(|items| { if idx < items.len() { items.remove(idx); } });
        if let Some(sid) = removed_sid {
            let still_has = grooming_items.get_untracked().iter().any(|it| it.service_id == sid);
            if !still_has {
                selected_service_items.update(|s| s.retain(|&x| x != sid));
            }
        }
        save_draft();
    };

    // Single-select within one service_type (旅宿/美容).
    // Replaces any previously-selected item of the same type; keeps the other type intact.
    let pick_single_service = move |id: i64, stype: &'static str| {
        let svcs = services_list.get();
        let mut keep: Vec<i64> = selected_service_items.get().into_iter()
            .filter(|sid| {
                svcs.iter().find(|s| s["id"].as_i64() == Some(*sid))
                    .and_then(|s| s["serviceType"].as_str())
                    .map(|t| t != stype).unwrap_or(true)
            })
            .collect();
        keep.push(id);
        selected_service_items.set(keep);
        save_draft();
        // Reload slots so duration reflects updated selection
        let d = selected_date.get();
        let pid = selected_pet_id.get();
        let ci = check_in_at.get();
        let co = check_out_at.get();
        if !d.is_empty() && !pid.is_empty() {
            service_at.set(String::new());
            load_slots(&d, &pid, &ci, &co);
        }
    };

    // ── selected pet info (for display) ─────────────────────────────────────
    let selected_pet_info = move || {
        let id = selected_pet_id.get();
        pets.get().into_iter().find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(id.clone()))
    };

    // ── navigate between steps ───────────────────────────────────────────────
    let go_step = move |s: &'static str| {
        error.set(String::new());
        step.set(s.to_string());
    };

    // step → URL: push a new history entry whenever the user moves between
    // wizard steps, so the browser back-button rewinds step by step. Skip when
    // the change originated from the URL (popstate) and skip "done" because the
    // success screen is handled with replaceState below.
    {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            let s = step.get();
            // 前台代客模式不在 /dashboard/new_appointment 路由，停用 URL 同步
            if is_fd_mode { return; }
            if syncing_from_url.get_untracked() { return; }
            if s == "done" { return; }
            let target_query = if s == "service" { String::new() } else { format!("?step={}", s) };
            let want_step = if s == "service" { None } else { Some(s.clone()) };
            let cur_step = location.query.get_untracked().get("step").map(|v| v.to_string());
            if cur_step == want_step { return; }
            let opts = NavigateOptions { scroll: false, ..Default::default() };
            navigate(&format!("/dashboard/new_appointment{}", target_query), opts);
        });
    }

    // URL → step: react to back/forward so the wizard rewinds with the browser.
    // If the URL asks for a step the draft no longer supports (e.g. user reached
    // "done", which wiped the draft, then pressed back), clamp down to whatever
    // the current draft permits — for a wiped draft that resolves to "service",
    // giving the user a fresh blank form instead of a stale wizard halfway through.
    {
        Effect::new(move |_| {
            let q = location.query.get();
            let cur = step.get_untracked();
            // 前台代客模式不隨 URL 同步 step
            if is_fd_mode { return; }
            // Ignore reactivity on `step` so this effect only fires on URL changes.
            if cur == "done" { return; }
            let requested = q.get("step").map(|v| v.to_string()).unwrap_or_else(|| "service".to_string());
            let target = clamp_step(&requested, max_reachable_step());
            if cur != target {
                syncing_from_url.set(true);
                step.set(target);
                syncing_from_url.set(false);
            }
        });
    }

    // 主寵物變更時，預載旅宿入住日曆當月的房間可用性（讓客滿/公休/維修日先 disable）。
    Effect::new(move |_| {
        let _ = selected_pet_id.get(); // 追蹤主寵物變化
        load_lodging_dates(ci_cal_year.get_untracked(), ci_cal_month.get_untracked());
    });

    // ── step: service selection ──────────────────────────────────────────────
    let on_select_service_type = move |btype: &'static str| {
        // Drop any selected services that don't match the new booking_type, so users
        // who switch (e.g. 旅宿 → 美容) don't carry over an irrelevant prior pick.
        let svcs = services_list.get();
        let keep: Vec<i64> = selected_service_items.get().into_iter()
            .filter(|sid| {
                let stype = svcs.iter().find(|s| s["id"].as_i64() == Some(*sid))
                    .and_then(|s| s["serviceType"].as_str()).unwrap_or("");
                match btype {
                    "美容" => stype == "美容",
                    "旅宿" => stype == "旅宿",
                    "旅宿+美容" => stype == "美容" || stype == "旅宿",
                    _ => false,
                }
            }).collect();
        // Also drop grooming_items whose service_id is no longer selected
        grooming_items.update(|items| items.retain(|it| keep.contains(&it.service_id)));
        selected_service_items.set(keep);
        booking_type.set(btype.to_string());
        save_draft();
        let pet_list = pets.get();
        // If only one pet, skip pet step
        if pet_list.len() == 1 {
            let pid = pet_list[0]["id"].as_i64().unwrap_or(0).to_string();
            selected_pet_id.set(pid.clone());
            selected_pet_ids.set(vec![pid.clone()]);
            load_service_items();
            load_date_status(&pid, cal_year.get_untracked(), cal_month.get_untracked());
            save_draft();
            go_step("items");
        } else if pet_list.is_empty() {
            // No pets → go to pet step which shows "add" prompt
            go_step("pet");
        } else {
            go_step("pet");
        }
    };

    // ── step: pet selection ──────────────────────────────────────────────────
    // Toggle 寵物選取：可選多隻同類型寵物，送出時拆成多筆預約。
    // 第一隻為「主寵物」用於載入 services / slots。
    let toggle_pet = move |pid: String| {
        let mut ids = selected_pet_ids.get();
        if ids.contains(&pid) {
            ids.retain(|x| x != &pid);
            // 若移除的是主寵物且還有其他寵物，把第一個設為新主寵物
            if selected_pet_id.get() == pid {
                let new_main = ids.first().cloned().unwrap_or_default();
                selected_pet_id.set(new_main.clone());
                if !new_main.is_empty() {
                    load_service_items();
                    load_date_status(&new_main, cal_year.get_untracked(), cal_month.get_untracked());
                }
            }
            selected_pet_ids.set(ids);
        } else {
            // 首隻寵物 → 設為主寵物並載入 services；後續寵物只加入清單
            if ids.is_empty() {
                selected_pet_id.set(pid.clone());
                load_service_items();
                load_date_status(&pid, cal_year.get_untracked(), cal_month.get_untracked());
            }
            ids.push(pid);
            selected_pet_ids.set(ids);
        }
        save_draft();
    };

    // ── submit quick-add pet (bottom sheet) ──────────────────────────────────
    let do_quick_add_pet = move |_| {
        let nm = qs_name.get();
        if nm.is_empty() { qs_error.set("請填寫寵物名稱".to_string()); return; }
        let new_type = qs_type.get();
        let cur_pet_type = selected_pet_info().map(|p| p["petType"].as_str().unwrap_or("").to_string()).unwrap_or_default();
        let body = json!({
            "name": nm,
            "pet_type": new_type,
            "breed": qs_breed.get().trim().to_string(),
            "age": qs_age.get().parse::<u32>().ok(),
        });
        spawn_local(async move {
            match api::post::<_, Value>("/pets", &body).await {
                Ok(resp) => {
                    let new_id = resp["petId"].as_i64().unwrap_or(0).to_string();
                    // Reload pets list
                    if let Ok(v) = api::get::<Value>("/pets").await {
                        pets.set(v.as_array().cloned().unwrap_or_default());
                    }
                    qs_name.set(String::new()); qs_breed.set(String::new()); qs_age.set(String::new());
                    qs_error.set(String::new());
                    if cur_pet_type.is_empty() {
                        // No pet was selected before → auto-select new pet and close
                        selected_pet_id.set(new_id.clone());
                        load_service_items();
                        save_draft();
                        sheet.set(String::new());
                    } else if cur_pet_type != new_type {
                        // Different species → show confirm dialog
                        pending_new_pet_id.set(new_id);
                        sheet.set("diff_species_confirm".to_string());
                    } else {
                        // Same species but already had a pet → ask if user wants to switch
                        pending_new_pet_id.set(new_id.clone());
                        sheet.set("switch_to_new".to_string());
                    }
                }
                Err(e) => qs_error.set(e),
            }
        });
    };

    // ── 確認頁「調整某筆 row」用 helpers ───────────────────────────────────────
    // 根據 (pet_id, row_idx) 抓出當前該 row 的服務 id（從主寵物 grooming_items 拿，因為服務內容對所有寵物相同）
    let row_service_id_at = move |row_idx: usize| -> i64 {
        grooming_items.get_untracked().get(row_idx).map(|r| r.service_id).unwrap_or(0)
    };
    // 拉取調整中的 (date, pet_id, service_id) 對應的 slots
    let reload_adjust_slots = move || {
        let pid = adjust_pet_id.get_untracked();
        let date = adjust_date.get_untracked();
        let sid = row_service_id_at(adjust_row_idx.get_untracked());
        // 主寵物 pid 為空時，用 selected_pet_id
        let real_pid = if pid.is_empty() { selected_pet_id.get_untracked() } else { pid };
        if real_pid.is_empty() || date.len() < 10 || sid == 0 { adjust_slots.set(vec![]); return; }
        let url = format!("/services/available-slots?pet_id={}&date={}&service_ids={}",
            real_pid, &date[..10], sid);
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&url).await {
                let slots = v["slots"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default();
                adjust_slots.set(slots);
            }
        });
    };
    // 打開調整 sheet：pet_id 空字串代表主寵物
    let open_adjust = move |pet_id: String, row_idx: usize| {
        adjust_pet_id.set(pet_id.clone());
        adjust_row_idx.set(row_idx);
        // 預填當前值
        let (cur_date, cur_gid, cur_time) = if pet_id.is_empty() {
            grooming_items.get_untracked().get(row_idx)
                .map(|r| (r.date.clone(), r.groomer_id.clone(), r.time.clone()))
                .unwrap_or_default()
        } else {
            pet_plans.get_untracked().get(&pet_id)
                .and_then(|rows| rows.get(row_idx).cloned())
                .map(|r| (r.date.clone(), r.groomer_id.clone(), r.time.clone()))
                .unwrap_or_default()
        };
        adjust_date.set(cur_date);
        adjust_groomer_id.set(cur_gid);
        adjust_time.set(cur_time);
        sheet.set("adjust".to_string());
        reload_adjust_slots();
    };
    // 套用調整：寫回對應的 row。
    // 注意：主寵物變動後若想觸發副寵物重排，呼叫端（UI 確認按鈕）會在 apply_adjust 後額外呼叫 compute_pet_plans。
    let apply_adjust = move || -> bool {
        let pid = adjust_pet_id.get_untracked();
        let idx = adjust_row_idx.get_untracked();
        let d = adjust_date.get_untracked();
        let g = adjust_groomer_id.get_untracked();
        let t = adjust_time.get_untracked();
        let is_main = pid.is_empty();
        if is_main {
            grooming_items.update(|items| {
                if let Some(r) = items.get_mut(idx) {
                    r.date = d.clone();
                    r.groomer_id = g.clone();
                    r.time = t.clone();
                }
            });
            save_draft();
        } else {
            pet_plans.update(|map| {
                if let Some(rows) = map.get_mut(&pid) {
                    if let Some(r) = rows.get_mut(idx) {
                        r.date = d.clone();
                        r.groomer_id = g.clone();
                        r.time = t.clone();
                    }
                }
            });
        }
        sheet.set(String::new());
        is_main
    };

    // ── 多寵物排程計算 ────────────────────────────────────────────────────────
    // 規則：
    //   - 指定美容師 → 同師、晚於主時段最近 bookable；找不到改往前找；都沒則往後找其他師（最後 fallback）
    //   - 隨機分配 → 同時段不同師；同時段任師也找不到 → 順延同師下一 bookable
    // 找不到任何匹配 → time="" 留空讓會員手動補
    let compute_pet_plans = move || {
        let bt = booking_type.get_untracked();
        if !bt.contains("美容") { pet_plans.set(std::collections::HashMap::new()); return; }
        let ids = selected_pet_ids.get_untracked();
        if ids.len() < 2 { pet_plans.set(std::collections::HashMap::new()); return; }
        let main_items = grooming_items.get_untracked();
        if main_items.is_empty() { return; }
        // 拷貝計算所需資料避免 closure 訴求問題
        let sub_pets: Vec<String> = ids.iter().skip(1).cloned().collect();
        let main_items_clone = main_items.clone();
        plans_loading.set(true);
        spawn_local(async move {
            let mut new_plans: std::collections::HashMap<String, Vec<GroomingItem>> =
                std::collections::HashMap::new();
            // 跨副寵物共享的「已佔用 (date, groomer_id, time)」清單，
            // 同時包含主寵物的初始時段，避免副寵物排到跟主寵物或彼此撞同師同時段。
            let mut taken: Vec<(String, String, String)> = main_items_clone.iter()
                .map(|r| (r.date.clone(), r.groomer_id.clone(), r.time.clone()))
                .filter(|(_, _, t)| !t.is_empty())
                .collect();
            for sub_pid in &sub_pets {
                let mut sub_rows: Vec<GroomingItem> = Vec::with_capacity(main_items_clone.len());
                for main_row in &main_items_clone {
                    let mut row = GroomingItem::new(main_row.service_id);
                    row.date = main_row.date.clone();
                    if let (Ok(y), Ok(m)) = (
                        main_row.date.get(..4).unwrap_or("").parse::<i32>(),
                        main_row.date.get(5..7).unwrap_or("").parse::<i32>(),
                    ) {
                        row.cal_year = y;
                        row.cal_month = m;
                    }
                    // 拉這個副寵物該日該服務的 slots
                    let url = format!(
                        "/services/available-slots?pet_id={}&date={}&service_ids={}",
                        sub_pid, main_row.date, main_row.service_id
                    );
                    let slots = match api::get::<Value>(&url).await {
                        Ok(v) => v["slots"].as_array().or_else(|| v.as_array()).cloned().unwrap_or_default(),
                        Err(_) => vec![],
                    };
                    row.slots = slots.clone();
                    // 找適合的 slot
                    let main_time = main_row.time.clone();
                    let main_gid = main_row.groomer_id.clone();
                    let row_date = main_row.date.clone();
                    let is_bookable = |s: &Value| s["type"].as_str().unwrap_or("bookable") == "bookable";
                    let not_taken = |s: &Value, taken: &[(String, String, String)]| {
                        let g = s["groomerId"].as_i64().unwrap_or(0).to_string();
                        let t = s["slotStart"].as_str().unwrap_or("").to_string();
                        !taken.iter().any(|(dd, gg, tt)| dd == &row_date && gg == &g && tt == &t)
                    };
                    let picked: Option<&Value> = if !main_gid.is_empty() {
                        // 指定美容師：同師、晚於主時段最近
                        let same_groomer = |s: &Value| s["groomerId"].as_i64().map(|n| n.to_string()).as_deref() == Some(main_gid.as_str());
                        slots.iter()
                            .filter(|s| is_bookable(s) && same_groomer(s) && not_taken(s, &taken)
                                && s["slotStart"].as_str().unwrap_or("") > main_time.as_str())
                            .min_by_key(|s| s["slotStart"].as_str().unwrap_or("").to_string())
                            // fallback 1：同師往前找最近
                            .or_else(|| slots.iter()
                                .filter(|s| is_bookable(s) && same_groomer(s) && not_taken(s, &taken)
                                    && s["slotStart"].as_str().unwrap_or("") < main_time.as_str())
                                .max_by_key(|s| s["slotStart"].as_str().unwrap_or("").to_string()))
                            // fallback 2：其他美容師同時段
                            .or_else(|| slots.iter()
                                .find(|s| is_bookable(s) && not_taken(s, &taken)
                                    && s["slotStart"].as_str() == Some(main_time.as_str())))
                    } else {
                        // 隨機分配：同時段不同美容師
                        let diff_groomer_same_time = slots.iter()
                            .find(|s| is_bookable(s) && not_taken(s, &taken)
                                && s["slotStart"].as_str() == Some(main_time.as_str()));
                        // fallback：同時段任何美容師（隨機代表使用者不在意美容師）
                        diff_groomer_same_time
                            // fallback 2：往後順延找任何 bookable
                            .or_else(|| slots.iter()
                                .filter(|s| is_bookable(s) && not_taken(s, &taken)
                                    && s["slotStart"].as_str().unwrap_or("") > main_time.as_str())
                                .min_by_key(|s| s["slotStart"].as_str().unwrap_or("").to_string()))
                    };
                    if let Some(s) = picked {
                        let g = s["groomerId"].as_i64().unwrap_or(0).to_string();
                        let t = s["slotStart"].as_str().unwrap_or("").to_string();
                        row.groomer_id = g.clone();
                        row.time = t.clone();
                        taken.push((row_date.clone(), g, t));
                    }
                    // 否則 row.time 留空，UI 上顯示「請手動設定」
                    sub_rows.push(row);
                }
                new_plans.insert(sub_pid.clone(), sub_rows);
            }
            pet_plans.set(new_plans);
            plans_loading.set(false);
        });
    };

    // ── final submit ─────────────────────────────────────────────────────────
    let do_submit = move |_| {
        let pet_ids = selected_pet_ids.get();
        let btype = booking_type.get();
        let sel_svcs = selected_service_items.get();
        let svcs = services_list.get();
        if pet_ids.is_empty() || sel_svcs.is_empty() {
            error.set("請選擇寵物和服務項目".to_string());
            return;
        }
        let lodging_sid: i64 = sel_svcs.iter().copied()
            .find(|sid| svcs.iter().find(|s| s["id"].as_i64() == Some(*sid))
                .and_then(|s| s["serviceType"].as_str()) == Some("旅宿"))
            .unwrap_or(0);

        let g_items = grooming_items.get();
        if btype.contains("美容") {
            if g_items.is_empty() {
                error.set("請至少安排一筆美容時段".to_string()); return;
            }
            for (i, it) in g_items.iter().enumerate() {
                if it.date.is_empty() || it.time.is_empty() {
                    error.set(format!("第 {} 筆美容時段尚未選擇日期或時段", i + 1));
                    return;
                }
            }
            // 純美容強制同一天
            if btype == "美容" {
                let first_date = g_items[0].date.clone();
                if g_items.iter().any(|it| it.date != first_date) {
                    error.set("純美容預約所有時段需在同一天".to_string()); return;
                }
            }
        }
        if btype.contains("旅宿") {
            if lodging_sid == 0 {
                error.set("請選擇一項旅宿服務".to_string()); return;
            }
            if check_in_at.get().is_empty() || check_out_at.get().is_empty() {
                error.set("請填寫入住與退房時間".to_string()); return;
            }
        }

        // 副寵物若有 row 沒 time → 阻擋送出
        let plans_snap = pet_plans.get();
        for (pid_str, rows) in &plans_snap {
            for (i, r) in rows.iter().enumerate() {
                if r.time.is_empty() {
                    error.set(format!("寵物 {} 的第 {} 筆美容時段尚未排定，請手動設定", pid_str, i + 1));
                    return;
                }
            }
        }

        loading.set(true);
        error.set(String::new());
        let ci = check_in_at.get();
        let co = check_out_at.get();
        let nt = notes.get();
        spawn_local(async move {
            // 主寵物（第 1 筆）使用 g_items；其他寵物用各自 plan
            let build_g_json = |rows: &[GroomingItem]| -> Vec<Value> {
                rows.iter().map(|it| {
                    let gid = it.groomer_id.parse::<i64>().ok();
                    json!({
                        "service_id": it.service_id,
                        "service_at": it.service_at(),
                        "groomer_id": gid,
                    })
                }).collect()
            };
            let mut last_err: Option<String> = None;
            for (idx, pid_str) in pet_ids.iter().enumerate() {
                let rows_for_pet: Vec<GroomingItem> = if idx == 0 {
                    g_items.clone()
                } else {
                    plans_snap.get(pid_str).cloned().unwrap_or_default()
                };
                let mut body = json!({
                    "pet_id": pid_str.parse::<i64>().unwrap_or(0),
                    "booking_type": btype,
                    "notes": nt,
                    "lodging_service_id": lodging_sid,
                    "check_in_at": ci,
                    "check_out_at": co,
                    "grooming_items": build_g_json(&rows_for_pet),
                    "service_ids": sel_svcs,
                });
                // 前台代客模式：帶上 member_id，後端據此建立到該會員名下
                if let Some(mid) = fd_member_id {
                    body["member_id"] = json!(mid);
                }
                if let Err(e) = api::post::<_, Value>("/appointments", &body).await {
                    last_err = Some(e);
                    break;
                }
            }
            match last_err {
                None => {
                    if !is_fd_mode {
                        let _ = SessionStorage::delete(DRAFT_KEY);
                        if let Some(history) = web_sys::window().and_then(|w| w.history().ok()) {
                            let _ = history.replace_state_with_url(
                                &wasm_bindgen::JsValue::NULL, "", Some("/dashboard/new_appointment"));
                        }
                    }
                    syncing_from_url.set(true);
                    step.set("done".to_string());
                    syncing_from_url.set(false);
                }
                Some(e) => { error.set(e); loading.set(false); }
            }
        });
    };

    // ── step indicator helper ────────────────────────────────────────────────
    let step_num = move || match step.get().as_str() {
        "service" => 1u8,
        "pet"     => 2,
        "items"   => 3,
        "date"    => 4,
        "confirm" => 5,
        _         => 0,
    };

    view! {
        <div class="booking-wizard">
            // ── done screen ─────────────────────────────────────────────────
            {move || if step.get() == "done" {
                view! {
                    <div class="booking-done-card">
                        <div style="font-size:3.5rem;margin-bottom:1rem;color:var(--sage-dark)"><span class="ms" style="font-size:3.5rem">"celebration"</span></div>
                        <div class="booking-done-title">"預約建立成功！"</div>
                        <div class="booking-done-sub">"我們已收到您的預約，請注意後續確認通知。"</div>
                        <div class="btn-group" style="justify-content:center;margin-top:1.5rem">
                            <button class="btn btn-primary"
                                on:click=move |_| active_page.set(if is_fd_mode { "fd_appointments" } else { "appointments" }.to_string())>
                                {if is_fd_mode { "返回每日排程" } else { "查看我的預約" }}
                            </button>
                            <button class="btn btn-secondary"
                                on:click=move |_| {
                                    booking_type.set(String::new()); selected_pet_id.set(String::new());
                                    selected_date.set(String::new()); service_at.set(String::new());
                                    check_in_at.set(String::new()); check_out_at.set(String::new());
                                    check_in_date.set(String::new()); check_in_time.set(String::new());
                                    check_out_date.set(String::new()); check_out_time.set(String::new());
                                    check_in_time_set.set(false); check_out_time_set.set(false);
                                    selected_service_items.set(vec![]); notes.set(String::new());
                                    grooming_items.set(vec![]);
                                    step.set("service".to_string());
                                }>
                                "再次預約"
                            </button>
                        </div>
                    </div>
                }.into_any()
            } else {
                // ── main wizard ─────────────────────────────────────────────
                view! {
                    <div>
                        <div style="display:flex;align-items:center;gap:1rem;margin-bottom:1.5rem">
                            <h1 class="page-title" style="margin-bottom:0">"建立預約"</h1>
                            <div class="booking-steps">
                                <div class=move || { let n = step_num(); if n == 1 { "booking-step active" } else if n > 1 { "booking-step done" } else { "booking-step" } }>
                                    <span class="step-dot">"1"</span><span class="step-label">"服務"</span>
                                </div>
                                <div class=move || { let n = step_num(); if n == 2 { "booking-step active" } else if n > 2 { "booking-step done" } else { "booking-step" } }>
                                    <span class="step-dot">"2"</span><span class="step-label">"寵物"</span>
                                </div>
                                <div class=move || { let n = step_num(); if n == 3 { "booking-step active" } else if n > 3 { "booking-step done" } else { "booking-step" } }>
                                    <span class="step-dot">"3"</span><span class="step-label">"項目"</span>
                                </div>
                                <div class=move || { let n = step_num(); if n == 4 { "booking-step active" } else if n > 4 { "booking-step done" } else { "booking-step" } }>
                                    <span class="step-dot">"4"</span><span class="step-label">"時段"</span>
                                </div>
                                <div class=move || { let n = step_num(); if n == 5 { "booking-step active" } else if n > 5 { "booking-step done" } else { "booking-step" } }>
                                    <span class="step-dot">"5"</span><span class="step-label">"確認"</span>
                                </div>
                            </div>
                        </div>

                        {if had_draft {
                            view! { <div class="alert alert-info">"已恢復上次未完成的預約草稿"</div> }.into_any()
                        } else { view! { <span></span> }.into_any() }}
                        {move || if !error.get().is_empty() {
                            view! { <div class="alert alert-error">{error.get()}</div> }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        // ── STEP 1: service type ──────────────────────────────
                        {move || if step.get() == "service" {
                            view! {
                                <div>
                                    <div class="section-title">"請選擇服務類型"</div>
                                    <div class="service-card-grid">
                                        <div class="service-card"
                                            class:selected=move || booking_type.get() == "美容"
                                            on:click=move |_| on_select_service_type("美容")>
                                            <div class="service-card-icon"><span class="ms">"content_cut"</span></div>
                                            <div class="service-card-label">"美容"</div>
                                            <div class="service-card-desc">"專業寵物美容、造型修剪"</div>
                                        </div>
                                        <div class="service-card"
                                            class:selected=move || booking_type.get() == "旅宿"
                                            on:click=move |_| on_select_service_type("旅宿")>
                                            <div class="service-card-icon"><span class="ms">"cottage"</span></div>
                                            <div class="service-card-label">"旅宿"</div>
                                            <div class="service-card-desc">"舒適安心的寵物住宿"</div>
                                        </div>
                                        <div class="service-card"
                                            class:selected=move || booking_type.get() == "旅宿+美容"
                                            on:click=move |_| on_select_service_type("旅宿+美容")>
                                            <div class="service-card-icon"><span class="ms">"spa"</span></div>
                                            <div class="service-card-label">"旅宿＋美容"</div>
                                            <div class="service-card-desc">"住宿期間一併安排美容"</div>
                                        </div>
                                    </div>
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        // ── STEP 2: pet selection (可多選同類型) ──────────────────
                        {move || if step.get() == "pet" {
                            view! {
                                <div>
                                    <div style="display:flex;align-items:center;gap:0.75rem;margin-bottom:0.5rem">
                                        <button class="btn btn-sm btn-secondary" on:click=move |_| go_step("service")>"← 上一步"</button>
                                        <div class="section-title" style="margin:0">"選擇要預約的寵物"</div>
                                    </div>
                                    <div class="alert alert-info" style="margin-bottom:0.75rem;font-size:0.85rem">
                                        "可一次選多隻同類型寵物，系統會自動建立多筆預約，方便後續分別管理。"
                                    </div>
                                    <div class="pet-card-grid">
                                        {move || {
                                            let selected_ids = selected_pet_ids.get();
                                            let main_pid = selected_pet_id.get();
                                            // 主寵物類型決定可選範圍
                                            let main_type = pets.get().iter()
                                                .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(main_pid.clone()))
                                                .and_then(|p| p["petType"].as_str().map(String::from))
                                                .unwrap_or_default();
                                            pets.get().iter().map(|p| {
                                                let pid = p["id"].as_i64().unwrap_or(0).to_string();
                                                let pname = p["name"].as_str().unwrap_or("").to_string();
                                                let ptype = p["petType"].as_str().unwrap_or("").to_string();
                                                let pbreed = p["breed"].as_str().unwrap_or("").to_string();
                                                let photo = media_url(p["photoUrl"].as_str().unwrap_or(""));
                                                let icon_src = if photo.is_empty() { breed_image(&ptype, &pbreed).to_string() } else { photo };
                                                let is_selected = selected_ids.contains(&pid);
                                                let type_blocked = !main_type.is_empty() && ptype != main_type && !is_selected;
                                                let pid_click = pid.clone();
                                                view! {
                                                    <div class="pet-card"
                                                        class:selected=is_selected
                                                        style=move || if type_blocked { "opacity:0.4;cursor:not-allowed".to_string() } else { String::new() }
                                                        title=if type_blocked { "不同種類不可一起預約".to_string() } else { String::new() }
                                                        on:click={
                                                            move |_| {
                                                                if type_blocked { return; }
                                                                toggle_pet(pid_click.clone());
                                                            }
                                                        }>
                                                        <img src=icon_src style="width:72px;height:72px;border-radius:50%;object-fit:cover;margin-bottom:0.5rem" />
                                                        <div class="pet-card-name">{pname}</div>
                                                        <div class="pet-card-type">{ptype}</div>
                                                    </div>
                                                }
                                            }).collect_view()
                                        }}
                                        <div class="pet-card" style="border-style:dashed"
                                            on:click=move |_| { qs_error.set(String::new()); sheet.set("add_pet".to_string()); }>
                                            <div class="pet-card-emoji"><span class="ms" style="font-size:2.5rem">"add_circle"</span></div>
                                            <div class="pet-card-name">"新增寵物"</div>
                                            <div class="pet-card-type">"加入新成員"</div>
                                        </div>
                                    </div>
                                    {move || {
                                        let ids = selected_pet_ids.get();
                                        if ids.is_empty() { return view! { <span></span> }.into_any(); }
                                        let names: Vec<String> = pets.get().iter()
                                            .filter(|p| p["id"].as_i64().map(|i| ids.contains(&i.to_string())).unwrap_or(false))
                                            .map(|p| p["name"].as_str().unwrap_or("").to_string())
                                            .collect();
                                        view! {
                                            <div class="prompt-card">
                                                <div class="prompt-card-icon"><span class="ms" style="font-size:1.8rem;color:var(--sage-dark)">"pets"</span></div>
                                                <div>
                                                    <div class="prompt-card-title">
                                                        {format!("已選 {} 隻：{}", ids.len(), names.join("、"))}
                                                    </div>
                                                    {if ids.len() >= 2 {
                                                        view! {
                                                            <div class="text-muted" style="font-size:0.8rem;margin-top:0.25rem">
                                                                {format!("將建立 {} 筆相同服務內容的預約", ids.len())}
                                                            </div>
                                                        }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}
                                                </div>
                                            </div>
                                        }.into_any()
                                    }}
                                    <button class="btn btn-primary w-full"
                                        disabled=move || selected_pet_ids.get().is_empty()
                                        on:click=move |_| { go_step("items"); }>
                                        "下一步：選擇服務項目 →"
                                    </button>
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        // ── STEP 3: date/time ─────────────────────────────────
                        // Layout rules:
                        //   "美容"         → show grooming date picker + slot chips only
                        //   "旅宿"         → show lodging check-in/out only
                        //   "旅宿+美容"    → show lodging first; once both times filled, show grooming
                        //                    date picker constrained to lodging window
                        {move || if step.get() == "date" {
                            let bt = booking_type.get();
                            let only_grooming = bt == "美容";
                            let only_lodging  = bt == "旅宿";
                            let combo         = bt == "旅宿+美容";

                            // For combo: grooming section becomes visible only after lodging times filled.
                            // Use boolean flags (not the time strings) so switching between time buttons
                            // does NOT re-render the expensive grooming calendar.
                            let lodging_filled = move || check_in_time_set.get() && check_out_time_set.get();

                            view! {
                                <div>
                                    <div style="display:flex;align-items:center;gap:0.75rem;margin-bottom:0.75rem">
                                        <button class="btn btn-sm btn-secondary"
                                            on:click=move |_| go_step("items")>"← 上一步"</button>
                                        <div class="section-title" style="margin:0">"選擇預約時間"</div>
                                    </div>

                                    // Pet indicator (支援多寵物)
                                    {move || {
                                        let ids = selected_pet_ids.get();
                                        if ids.is_empty() { return view! { <span></span> }.into_any(); }
                                        let all = pets.get();
                                        let chosen: Vec<&Value> = all.iter()
                                            .filter(|p| p["id"].as_i64().map(|i| ids.contains(&i.to_string())).unwrap_or(false))
                                            .collect();
                                        let ptype = chosen.first()
                                            .and_then(|p| p["petType"].as_str()).unwrap_or("").to_string();
                                        let pbreed = chosen.first()
                                            .and_then(|p| p["breed"].as_str()).unwrap_or("").to_string();
                                        let icon_src = breed_image(&ptype, &pbreed);
                                        let label = if chosen.len() >= 2 {
                                            format!("預約寵物（{} 隻）：{}", chosen.len(),
                                                chosen.iter().map(|p| p["name"].as_str().unwrap_or("")).collect::<Vec<_>>().join("、"))
                                        } else {
                                            format!("預約寵物：{}", chosen.first().and_then(|p| p["name"].as_str()).unwrap_or(""))
                                        };
                                        view! {
                                            <div class="prompt-card" style="margin-bottom:1rem">
                                                <div class="prompt-card-icon">
                                                    <img src=icon_src style="width:48px;height:48px;border-radius:50%;object-fit:cover" />
                                                </div>
                                                <div>
                                                    <div class="prompt-card-title">{label}</div>
                                                    <div class="prompt-card-actions">
                                                        <button class="btn btn-sm btn-secondary"
                                                            on:click=move |_| go_step("pet")>
                                                            "切換 / 新增寵物"
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                        }.into_any()
                                    }}

                                    // Selected services indicator
                                    {move || {
                                        let svcs = services_list.get();
                                        let sel = selected_service_items.get();
                                        let picked: Vec<String> = sel.iter().filter_map(|sid| {
                                            svcs.iter().find(|s| s["id"].as_i64() == Some(*sid))
                                                .map(|s| {
                                                    let n = s["name"].as_str().unwrap_or("");
                                                    let d = s["durationMin"].as_i64().unwrap_or(0);
                                                    let t = s["serviceType"].as_str().unwrap_or("");
                                                    if t == "美容" { format!("{} ({} min)", n, d) } else { n.to_string() }
                                                })
                                        }).collect();
                                        if picked.is_empty() { return view! { <span></span> }.into_any(); }
                                        view! {
                                            <div class="prompt-card" style="margin-bottom:1rem">
                                                <div class="prompt-card-icon"><span class="ms" style="font-size:1.8rem;color:var(--sage-dark)">"assignment"</span></div>
                                                <div>
                                                    <div class="prompt-card-title">"已選服務："{picked.join("、")}</div>
                                                    <div class="prompt-card-actions">
                                                        <button class="btn btn-sm btn-secondary"
                                                            on:click=move |_| go_step("items")>
                                                            "修改服務項目"
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                        }.into_any()
                                    }}

                                    <div class="card">
                                        // ── Lodging section (旅宿 or 旅宿+美容) ──────────────
                                        {move || if only_lodging || combo {
                                            view! {
                                                <div>
                                                    {if combo {
                                                        view! { <div class="section-title">"① 住宿時間"</div> }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}

                                                    // ── 入住日期月曆 ──
                                                    <div class="form-group">
                                                        <label>"入住日期"</label>
                                                        <div class="cal-nav" style="display:flex;align-items:center;gap:0.5rem;margin-bottom:0.5rem">
                                                            <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                                let (y, m) = if ci_cal_month.get() == 1 {
                                                                    (ci_cal_year.get() - 1, 12)
                                                                } else {
                                                                    (ci_cal_year.get(), ci_cal_month.get() - 1)
                                                                };
                                                                // Don't allow navigating before current month
                                                                let now2 = js_sys::Date::new_0();
                                                                let ny = now2.get_full_year() as i32;
                                                                let nm = now2.get_month() as i32 + 1;
                                                                if y > ny || (y == ny && m >= nm) {
                                                                    ci_cal_year.set(y); ci_cal_month.set(m);
                                                                    load_lodging_dates(y, m);
                                                                }
                                                            }>"←"</button>
                                                            <span style="font-weight:600;min-width:6rem;text-align:center">
                                                                {move || format!("{} 年 {} 月", ci_cal_year.get(), ci_cal_month.get())}
                                                            </span>
                                                            <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                                let (y, m) = if ci_cal_month.get() == 12 {
                                                                    (ci_cal_year.get() + 1, 1)
                                                                } else {
                                                                    (ci_cal_year.get(), ci_cal_month.get() + 1)
                                                                };
                                                                ci_cal_year.set(y); ci_cal_month.set(m);
                                                                load_lodging_dates(y, m);
                                                            }>"→"</button>
                                                        </div>
                                                        <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:2px;margin-bottom:2px;text-align:center;font-size:0.75rem;color:var(--text-soft)">
                                                            <span>"日"</span><span>"一"</span><span>"二"</span>
                                                            <span>"三"</span><span>"四"</span><span>"五"</span><span>"六"</span>
                                                        </div>
                                                        {move || {
                                                            let y = ci_cal_year.get();
                                                            let m = ci_cal_month.get();
                                                            let now2 = js_sys::Date::new_0();
                                                            let today_str = format!("{:04}-{:02}-{:02}", now2.get_full_year(), now2.get_month()+1, now2.get_date());
                                                            let now_h = now2.get_hours() as i32;
                                                            let sel = check_in_date.get();
                                                            let first_js = js_sys::Date::new_with_year_month_day(y as u32, (m-1) as i32, 1);
                                                            let first_wd = first_js.get_day() as usize;
                                                            let days_in_month = {
                                                                let next = if m == 12 { js_sys::Date::new_with_year_month_day((y+1) as u32, 0i32, 1) }
                                                                           else { js_sys::Date::new_with_year_month_day(y as u32, m as i32, 1) };
                                                                let this = js_sys::Date::new_with_year_month_day(y as u32, (m-1) as i32, 1);
                                                                ((next.get_time() - this.get_time()) / 86400000.0) as u32
                                                            };
                                                            let mut cells: Vec<leptos::prelude::AnyView> = vec![];
                                                            for _ in 0..first_wd { cells.push(view! { <span></span> }.into_any()); }
                                                            for d in 1..=days_in_month {
                                                                let date_str = format!("{:04}-{:02}-{:02}", y, m, d);
                                                                let ds2 = date_str.clone();
                                                                // Today is also disabled if current time >= 18:00 (all slots passed)
                                                                let is_past = date_str < today_str || (date_str == today_str && now_h >= 18);
                                                                // 該日所有房間客滿，或被場館公休 / 房間維修覆蓋 → 不可入住
                                                                let no_room = lodging_date_status.get().get(&date_str).map(|s| s == "no_resource").unwrap_or(false);
                                                                let is_sel = sel == date_str;
                                                                let (bg, disabled) = if is_past {
                                                                    ("background:#f1f5f9;color:#94a3b8;cursor:not-allowed", true)
                                                                } else if no_room {
                                                                    ("background:#fef2f2;color:#cbd5e1;cursor:not-allowed;text-decoration:line-through", true)
                                                                } else if is_sel {
                                                                    ("background:#5c7a6c;color:#fff;font-weight:700;border-radius:6px;cursor:pointer;box-shadow:0 0 0 2px #3d5248", false)
                                                                } else {
                                                                    ("background:#f0fdf4;color:#15803d;cursor:pointer;border-radius:6px", false)
                                                                };
                                                                if disabled {
                                                                    let title = if no_room && !is_past { "該日無可用房間（客滿或公休 / 維修）" } else { "" };
                                                                    cells.push(view! {
                                                                        <span title=title style=format!("text-align:center;padding:0.4rem 0;font-size:0.85rem;{}", bg)>{d}</span>
                                                                    }.into_any());
                                                                } else {
                                                                    cells.push(view! {
                                                                        <span
                                                                            style=format!("text-align:center;padding:0.4rem 0;font-size:0.85rem;{}", bg)
                                                                            on:click=move |_| {
                                                                                check_in_date.set(ds2.clone());
                                                                                check_in_time.set(String::new());
                                                                                check_in_at.set(String::new());
                                                                                check_in_time_set.set(false);
                                                                                check_out_date.set(String::new());
                                                                                check_out_time.set(String::new());
                                                                                check_out_at.set(String::new());
                                                                                check_out_time_set.set(false);
                                                                                selected_date.set(String::new());
                                                                                service_at.set(String::new());
                                                                                available_slots.set(vec![]);
                                                                                // Sync checkout calendar to same month
                                                                                co_cal_year.set(y);
                                                                                co_cal_month.set(m);
                                                                                save_draft();
                                                                            }>
                                                                            {d}
                                                                        </span>
                                                                    }.into_any());
                                                                }
                                                            }
                                                            view! {
                                                                <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:2px">
                                                                    {cells.into_iter().collect_view()}
                                                                </div>
                                                            }.into_any()
                                                        }}
                                                    </div>

                                                    // ── 入住時間按鈕（09:00–18:00，選了日期才顯示） ──
                                                    {move || {
                                                        let d = check_in_date.get();
                                                        if d.is_empty() { return view! { <span></span> }.into_any(); }
                                                        let now_js2 = js_sys::Date::new_0();
                                                        let today_str = format!("{:04}-{:02}-{:02}", now_js2.get_full_year(), now_js2.get_month()+1, now_js2.get_date());
                                                        let now_h = now_js2.get_hours() as i32;
                                                        let now_min = now_js2.get_minutes() as i32;
                                                        let is_today = d == today_str;
                                                        // 09:00–18:00 every 30 min → indices 18..=36
                                                        let slots_30: Vec<String> = (18..=36).map(|i| {
                                                            format!("{:02}:{:02}", i / 2, if i % 2 == 0 { 0 } else { 30 })
                                                        }).collect();
                                                        view! {
                                                            <div class="form-group">
                                                                <label>"入住時間"</label>
                                                                <div style="display:flex;flex-wrap:wrap;gap:0.4rem;margin-top:0.4rem">
                                                                    {slots_30.into_iter().map(|t| {
                                                                        let t2 = t.clone();
                                                                        let parts: Vec<&str> = t.split(':').collect();
                                                                        let slot_h = parts[0].parse::<i32>().unwrap_or(0);
                                                                        let slot_m = parts[1].parse::<i32>().unwrap_or(0);
                                                                        let is_past = is_today && (slot_h < now_h || (slot_h == now_h && slot_m <= now_min));
                                                                        if is_past {
                                                                            view! {
                                                                                <button class="btn btn-sm" disabled=true
                                                                                    style="opacity:0.35;cursor:not-allowed">{t}</button>
                                                                            }.into_any()
                                                                        } else {
                                                                            let t_cmp = t.clone();
                                                                            view! {
                                                                                <button
                                                                                    class=move || if check_in_time.get() == t_cmp { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                                    on:click=move |_| {
                                                                                        let t2b = t2.clone();
                                                                                        let dt = format!("{}T{}", check_in_date.get(), t2b);
                                                                                        batch(move || {
                                                                                            check_in_time.set(t2b.clone());
                                                                                            check_in_at.set(dt);
                                                                                            check_in_time_set.set(true);
                                                                                        });
                                                                                        save_draft();
                                                                                    }>{t}</button>
                                                                            }.into_any()
                                                                        }
                                                                    }).collect_view()}
                                                                </div>
                                                            </div>
                                                        }.into_any()
                                                    }}

                                                    // ── 退房日期月曆（入住時間選了才顯示） ──
                                                    {move || if !check_in_at.get().is_empty() {
                                                        let ci_d = check_in_date.get();
                                                        view! {
                                                            <div>
                                                                <div class="form-group">
                                                                    <label>"退房日期"</label>
                                                                    <div class="cal-nav" style="display:flex;align-items:center;gap:0.5rem;margin-bottom:0.5rem">
                                                                        <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                                            let (y, m) = if co_cal_month.get() == 1 {
                                                                                (co_cal_year.get() - 1, 12)
                                                                            } else {
                                                                                (co_cal_year.get(), co_cal_month.get() - 1)
                                                                            };
                                                                            // Don't navigate before check-in month
                                                                            let ci_parts: Vec<&str> = ci_d.split('-').collect();
                                                                            let ci_y = ci_parts.get(0).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                                                                            let ci_m = ci_parts.get(1).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                                                                            if y > ci_y || (y == ci_y && m >= ci_m) {
                                                                                co_cal_year.set(y); co_cal_month.set(m);
                                                                            }
                                                                        }>"←"</button>
                                                                        <span style="font-weight:600;min-width:6rem;text-align:center">
                                                                            {move || format!("{} 年 {} 月", co_cal_year.get(), co_cal_month.get())}
                                                                        </span>
                                                                        <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                                            let (y, m) = if co_cal_month.get() == 12 {
                                                                                (co_cal_year.get() + 1, 1)
                                                                            } else {
                                                                                (co_cal_year.get(), co_cal_month.get() + 1)
                                                                            };
                                                                            co_cal_year.set(y); co_cal_month.set(m);
                                                                        }>"→"</button>
                                                                    </div>
                                                                    <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:2px;margin-bottom:2px;text-align:center;font-size:0.75rem;color:var(--text-soft)">
                                                                        <span>"日"</span><span>"一"</span><span>"二"</span>
                                                                        <span>"三"</span><span>"四"</span><span>"五"</span><span>"六"</span>
                                                                    </div>
                                                                    {move || {
                                                                        let y = co_cal_year.get();
                                                                        let m = co_cal_month.get();
                                                                        let ci_date_val = check_in_date.get();
                                                                        let sel = check_out_date.get();
                                                                        let now_co = js_sys::Date::new_0();
                                                                        let today_str = format!("{:04}-{:02}-{:02}", now_co.get_full_year(), now_co.get_month()+1, now_co.get_date());
                                                                        let now_h = now_co.get_hours() as i32;
                                                                        let first_js = js_sys::Date::new_with_year_month_day(y as u32, (m-1) as i32, 1);
                                                                        let first_wd = first_js.get_day() as usize;
                                                                        let days_in_month = {
                                                                            let next = if m == 12 { js_sys::Date::new_with_year_month_day((y+1) as u32, 0i32, 1) }
                                                                                       else { js_sys::Date::new_with_year_month_day(y as u32, m as i32, 1) };
                                                                            let this = js_sys::Date::new_with_year_month_day(y as u32, (m-1) as i32, 1);
                                                                            ((next.get_time() - this.get_time()) / 86400000.0) as u32
                                                                        };
                                                                        let mut cells: Vec<leptos::prelude::AnyView> = vec![];
                                                                        for _ in 0..first_wd { cells.push(view! { <span></span> }.into_any()); }
                                                                        for d in 1..=days_in_month {
                                                                            let date_str = format!("{:04}-{:02}-{:02}", y, m, d);
                                                                            let ds2 = date_str.clone();
                                                                            // Checkout must be >= check-in date; today disabled if >= 18:00
                                                                            let today_full_past = date_str == today_str && now_h >= 18;
                                                                            let before_ci = date_str < ci_date_val || today_full_past;
                                                                            let is_sel = sel == date_str;
                                                                            let (bg, disabled) = if before_ci {
                                                                                ("background:#f1f5f9;color:#94a3b8;cursor:not-allowed", true)
                                                                            } else if is_sel {
                                                                                ("background:#5c7a6c;color:#fff;font-weight:700;border-radius:6px;cursor:pointer;box-shadow:0 0 0 2px #3d5248", false)
                                                                            } else {
                                                                                ("background:#f0fdf4;color:#15803d;cursor:pointer;border-radius:6px", false)
                                                                            };
                                                                            if disabled {
                                                                                cells.push(view! {
                                                                                    <span style=format!("text-align:center;padding:0.4rem 0;font-size:0.85rem;{}", bg)>{d}</span>
                                                                                }.into_any());
                                                                            } else {
                                                                                cells.push(view! {
                                                                                    <span
                                                                                        style=format!("text-align:center;padding:0.4rem 0;font-size:0.85rem;{}", bg)
                                                                                        on:click=move |_| {
                                                                                            check_out_date.set(ds2.clone());
                                                                                            check_out_time.set(String::new());
                                                                                            check_out_at.set(String::new());
                                                                                            check_out_time_set.set(false);
                                                                                            selected_date.set(String::new());
                                                                                            service_at.set(String::new());
                                                                                            available_slots.set(vec![]);
                                                                                            save_draft();
                                                                                        }>
                                                                                        {d}
                                                                                    </span>
                                                                                }.into_any());
                                                                            }
                                                                        }
                                                                        view! {
                                                                            <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:2px">
                                                                                {cells.into_iter().collect_view()}
                                                                            </div>
                                                                        }.into_any()
                                                                    }}
                                                                </div>
                                                                // ── 退房時間按鈕（09:00–18:00，選了退房日期才顯示） ──
                                                                {move || {
                                                                    let d = check_out_date.get();
                                                                    if d.is_empty() { return view! { <span></span> }.into_any(); }
                                                                    let ci_date_val = check_in_date.get();
                                                                    let ci_time_val = check_in_time.get();
                                                                    let ci_h = ci_time_val.split(':').next().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                                                                    let ci_m = ci_time_val.split(':').nth(1).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                                                                    let is_same_day = d == ci_date_val;
                                                                    // 09:00–18:00 every 30 min
                                                                    let slots_30: Vec<String> = (18..=36).map(|i| {
                                                                        format!("{:02}:{:02}", i / 2, if i % 2 == 0 { 0 } else { 30 })
                                                                    }).collect();
                                                                    view! {
                                                                        <div class="form-group">
                                                                            <label>"退房時間"</label>
                                                                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem;margin-top:0.4rem">
                                                                                {slots_30.into_iter().map(|t| {
                                                                                    let t2 = t.clone();
                                                                                    let parts: Vec<&str> = t.split(':').collect();
                                                                                    let slot_h = parts[0].parse::<i32>().unwrap_or(0);
                                                                                    let slot_m = parts[1].parse::<i32>().unwrap_or(0);
                                                                                    let before_checkin = is_same_day && (slot_h < ci_h || (slot_h == ci_h && slot_m <= ci_m));
                                                                                    if before_checkin {
                                                                                        view! {
                                                                                            <button class="btn btn-sm" disabled=true
                                                                                                style="opacity:0.35;cursor:not-allowed">{t}</button>
                                                                                        }.into_any()
                                                                                    } else {
                                                                                        let t_cmp = t.clone();
                                                                                        view! {
                                                                                            <button
                                                                                                class=move || if check_out_time.get() == t_cmp { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                                                on:click=move |_| {
                                                                                                    let t2b = t2.clone();
                                                                                                    let dt = format!("{}T{}", check_out_date.get(), t2b);
                                                                                                    batch(move || {
                                                                                                        check_out_time.set(t2b.clone());
                                                                                                        check_out_time_set.set(true);
                                                                                                        check_out_at.set(dt);
                                                                                                    });
                                                                                                    save_draft();
                                                                                                }>{t}</button>
                                                                                        }.into_any()
                                                                                    }
                                                                                }).collect_view()}
                                                                            </div>
                                                                        </div>
                                                                    }.into_any()
                                                                }}
                                                            </div>
                                                        }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}

                                        // ── Grooming section: multi-row builder (one row per booked grooming occurrence) ──
                                        {move || if only_grooming || (combo && lodging_filled()) {
                                            // Use _untracked here so we don't subscribe to grooming_items inside the outer closure;
                                            // each row renders via its own reactive scope below.
                                            let items_snapshot = grooming_items.get();
                                            let svcs = services_list.get();
                                            let combo_ci_str = if combo { check_in_at.get().get(..10).unwrap_or("").to_string() } else { String::new() };
                                            let combo_co_str = if combo { check_out_at.get().get(..10).unwrap_or("").to_string() } else { String::new() };
                                            view! {
                                                <div>
                                                    {if combo {
                                                        view! {
                                                            <div>
                                                                <div class="section-title">"② 美容時間"</div>
                                                                <div class="alert alert-info" style="margin-bottom:0.75rem;font-size:0.85rem">
                                                                    "請選擇住宿期間內的美容日期與時段。每一筆美容時段可獨立選擇日期、時段、美容師。"
                                                                </div>
                                                            </div>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div class="alert alert-info" style="margin-bottom:0.75rem;font-size:0.85rem">
                                                                "美容預約所有服務需在「同一天」完成；如需同一個服務做多次，請按下方「+ 增加美容時段」。"
                                                            </div>
                                                        }.into_any()
                                                    }}

                                                    // ── Row for each grooming_items entry ──
                                                    {items_snapshot.iter().enumerate().map(|(idx, item)| {
                                                        let it = item.clone();
                                                        let sid = it.service_id;
                                                        let svc_meta = svcs.iter().find(|s| s["id"].as_i64() == Some(sid)).cloned();
                                                        let svc_name = svc_meta.as_ref().and_then(|s| s["name"].as_str()).unwrap_or("").to_string();
                                                        let svc_dur  = svc_meta.as_ref().and_then(|s| s["durationMin"].as_i64()).unwrap_or(0);
                                                        let combo_ci_local = combo_ci_str.clone();
                                                        let combo_co_local = combo_co_str.clone();
                                                        view! {
                                                            <div class="card" style="margin-bottom:0.75rem;border-left:3px solid var(--sage)">
                                                                <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:0.5rem">
                                                                    <div style="font-weight:600">
                                                                        {format!("第 {} 筆：{} ({}min)", idx + 1, svc_name, svc_dur)}
                                                                    </div>
                                                                    <button class="btn btn-sm btn-secondary"
                                                                        on:click=move |_| remove_grooming_row(idx)>
                                                                        "－ 移除此筆"
                                                                    </button>
                                                                </div>

                                                                // ── 月曆 (per-row) ──
                                                                <div class="form-group">
                                                                    <label>"美容日期"</label>
                                                                    <div class="cal-nav" style="display:flex;align-items:center;gap:0.5rem;margin-bottom:0.5rem">
                                                                        <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                                            grooming_items.update(|items| {
                                                                                if let Some(r) = items.get_mut(idx) {
                                                                                    if r.cal_month == 1 { r.cal_year -= 1; r.cal_month = 12; }
                                                                                    else { r.cal_month -= 1; }
                                                                                }
                                                                            });
                                                                            load_date_status_for_item(idx);
                                                                        }>"←"</button>
                                                                        <span style="font-weight:600;min-width:6rem;text-align:center">
                                                                            {move || {
                                                                                let items = grooming_items.get();
                                                                                items.get(idx).map(|r| format!("{} 年 {} 月", r.cal_year, r.cal_month)).unwrap_or_default()
                                                                            }}
                                                                        </span>
                                                                        <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                                            grooming_items.update(|items| {
                                                                                if let Some(r) = items.get_mut(idx) {
                                                                                    if r.cal_month == 12 { r.cal_year += 1; r.cal_month = 1; }
                                                                                    else { r.cal_month += 1; }
                                                                                }
                                                                            });
                                                                            load_date_status_for_item(idx);
                                                                        }>"→"</button>
                                                                    </div>
                                                                    <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:2px;margin-bottom:2px;text-align:center;font-size:0.75rem;color:var(--text-soft)">
                                                                        <span>"日"</span><span>"一"</span><span>"二"</span>
                                                                        <span>"三"</span><span>"四"</span><span>"五"</span><span>"六"</span>
                                                                    </div>
                                                                    {move || {
                                                                        let items = grooming_items.get();
                                                                        let row = match items.get(idx) { Some(r) => r.clone(), None => return view! { <span></span> }.into_any() };
                                                                        let y = row.cal_year;
                                                                        let m = row.cal_month;
                                                                        let status_map = &row.date_status;
                                                                        let sel_date = row.date.clone();
                                                                        let cci = combo_ci_local.clone();
                                                                        let cco = combo_co_local.clone();
                                                                        // 純美容預約規則：所有美容時段必須是同一天（以第一筆 row 的日期為準）
                                                                        let lock_to_date = if only_grooming {
                                                                            items.first().map(|r| r.date.clone()).filter(|d| !d.is_empty() && idx > 0)
                                                                        } else { None };
                                                                        let first_js = js_sys::Date::new_with_year_month_day(y as u32, (m - 1) as i32, 1);
                                                                        let first_wd = first_js.get_day() as usize;
                                                                        let days_in_month = {
                                                                            let next = if m == 12 { js_sys::Date::new_with_year_month_day((y+1) as u32, 0i32, 1) }
                                                                                       else { js_sys::Date::new_with_year_month_day(y as u32, m as i32, 1) };
                                                                            let this = js_sys::Date::new_with_year_month_day(y as u32, (m-1) as i32, 1);
                                                                            ((next.get_time() - this.get_time()) / 86400000.0) as u32
                                                                        };
                                                                        let mut cells: Vec<leptos::prelude::AnyView> = vec![];
                                                                        for _ in 0..first_wd { cells.push(view! { <span></span> }.into_any()); }
                                                                        for d in 1..=days_in_month {
                                                                            let date_str = format!("{:04}-{:02}-{:02}", y, m, d);
                                                                            let ds = date_str.clone();
                                                                            let ds2 = date_str.clone();
                                                                            let status = status_map.get(&date_str).cloned().unwrap_or_default();
                                                                            let out_of_window = (combo && (
                                                                                (!cci.is_empty() && ds < cci) || (!cco.is_empty() && ds > cco)
                                                                            )) || lock_to_date.as_ref().map(|locked| &ds != locked).unwrap_or(false);
                                                                            let is_sel = sel_date == date_str;
                                                                            let (bg, disabled) = if out_of_window {
                                                                                ("opacity:0.3;cursor:not-allowed", true)
                                                                            } else {
                                                                                match status.as_str() {
                                                                                    "past"        => ("background:#f1f5f9;color:#94a3b8;cursor:not-allowed", true),
                                                                                    "no_resource" => ("background:#f1f5f9;color:#94a3b8;cursor:not-allowed", true),
                                                                                    "no_slots"    => ("background:#fff7ed;color:#c2410c;cursor:not-allowed", true),
                                                                                    "available"   => if is_sel {
                                                                                        ("background:#5c7a6c;color:#fff;font-weight:700;border-radius:6px;box-shadow:0 0 0 2px #3d5248", false)
                                                                                    } else {
                                                                                        ("background:#f0fdf4;color:#15803d;cursor:pointer;border-radius:6px", false)
                                                                                    },
                                                                                    _ => ("background:#f1f5f9;color:#94a3b8;cursor:not-allowed", true),
                                                                                }
                                                                            };
                                                                            if disabled {
                                                                                cells.push(view! {
                                                                                    <span style=format!("text-align:center;padding:0.4rem 0;font-size:0.85rem;{}", bg)>{d}</span>
                                                                                }.into_any());
                                                                            } else {
                                                                                cells.push(view! {
                                                                                    <span style=format!("text-align:center;padding:0.4rem 0;font-size:0.85rem;{}", bg)
                                                                                        on:click=move |_| {
                                                                                            let prev_date = grooming_items.get_untracked().get(idx).map(|r| r.date.clone()).unwrap_or_default();
                                                                                            // 純美容、改的是第一筆 row → 其他 rows 也跟著同步日期；同步處理需要收集要重 load 的 idx
                                                                                            let sync_other_rows = only_grooming && idx == 0 && prev_date != ds2;
                                                                                            let mut to_load: Vec<usize> = vec![];
                                                                                            grooming_items.update(|items| {
                                                                                                if let Some(r) = items.get_mut(idx) {
                                                                                                    r.date = ds2.clone();
                                                                                                    r.time = String::new();
                                                                                                    r.groomer_id = String::new();
                                                                                                    r.slots = vec![];
                                                                                                }
                                                                                                if sync_other_rows {
                                                                                                    for (i, r) in items.iter_mut().enumerate() {
                                                                                                        if i == 0 { continue; }
                                                                                                        r.date = ds2.clone();
                                                                                                        r.time = String::new();
                                                                                                        r.groomer_id = String::new();
                                                                                                        r.slots = vec![];
                                                                                                        if let (Ok(y), Ok(m)) = (ds2[..4].parse::<i32>(), ds2[5..7].parse::<i32>()) {
                                                                                                            r.cal_year = y;
                                                                                                            r.cal_month = m;
                                                                                                        }
                                                                                                        to_load.push(i);
                                                                                                    }
                                                                                                }
                                                                                            });
                                                                                            load_slots_for_item(idx);
                                                                                            for i in to_load { load_slots_for_item(i); }
                                                                                            save_draft();
                                                                                        }>
                                                                                        {d}
                                                                                    </span>
                                                                                }.into_any());
                                                                            }
                                                                        }
                                                                        view! {
                                                                            <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:2px">
                                                                                {cells.into_iter().collect_view()}
                                                                            </div>
                                                                        }.into_any()
                                                                    }}
                                                                    <div style="display:flex;gap:0.75rem;margin-top:0.6rem;font-size:0.75rem;flex-wrap:wrap">
                                                                        <span><span style="display:inline-block;width:10px;height:10px;background:#f0fdf4;border:1px solid #86efac;border-radius:2px;margin-right:3px"></span>"可預約"</span>
                                                                        <span><span style="display:inline-block;width:10px;height:10px;background:#fff7ed;border:1px solid #fdba74;border-radius:2px;margin-right:3px"></span>"已額滿"</span>
                                                                        <span><span style="display:inline-block;width:10px;height:10px;background:#f1f5f9;border:1px solid #cbd5e1;border-radius:2px;margin-right:3px"></span>"不可預約"</span>
                                                                    </div>
                                                                </div>

                                                                // ── 美容師 & 時段 (per-row) ──
                                                                {move || {
                                                                    let items = grooming_items.get();
                                                                    let row = match items.get(idx) { Some(r) => r.clone(), None => return view! { <span></span> }.into_any() };
                                                                    let slots = row.slots.clone();
                                                                    let date_chosen = !row.date.is_empty();
                                                                    if slots.is_empty() {
                                                                        return if date_chosen {
                                                                            view! { <div class="alert alert-error" style="font-size:0.85rem">"此日期無可用美容時段，請選擇其他日期"</div> }.into_any()
                                                                        } else { view! { <span></span> }.into_any() };
                                                                    }
                                                                    // Collect unique groomers
                                                                    let mut seen: Vec<String> = vec![];
                                                                    let mut groomers: Vec<(String, String)> = vec![];
                                                                    for s in &slots {
                                                                        let gid = s["groomerId"].as_i64().unwrap_or(0).to_string();
                                                                        let gname = s["groomerName"].as_str().unwrap_or("").to_string();
                                                                        if !seen.contains(&gid) { seen.push(gid.clone()); groomers.push((gid, gname)); }
                                                                    }
                                                                    let sel_gid = row.groomer_id.clone();
                                                                    let sel_time = row.time.clone();
                                                                    let visible_slots: Vec<_> = slots.iter().filter(|s| {
                                                                        sel_gid.is_empty() || s["groomerId"].as_i64().unwrap_or(0).to_string() == sel_gid
                                                                    }).cloned().collect();
                                                                    // 本次預約中「同 date 的其他 row」已選時段 → 視為 cross-row 衝突
                                                                    let svcs_for_dur = services_list.get();
                                                                    let cross_row_busy: Vec<(String, String)> = items.iter().enumerate()
                                                                        .filter_map(|(j, other)| {
                                                                            if j == idx { return None; }
                                                                            if other.date != row.date { return None; }
                                                                            if other.time.is_empty() { return None; }
                                                                            let dur = svcs_for_dur.iter()
                                                                                .find(|s| s["id"].as_i64() == Some(other.service_id))
                                                                                .and_then(|s| s["durationMin"].as_i64())
                                                                                .unwrap_or(0);
                                                                            if dur <= 0 { return None; }
                                                                            // 算 end_time（"HH:MM" + dur min）
                                                                            let parts: Vec<&str> = other.time.split(':').collect();
                                                                            if parts.len() != 2 { return None; }
                                                                            let h: i64 = parts[0].parse().ok()?;
                                                                            let m: i64 = parts[1].parse().ok()?;
                                                                            let total_min = h * 60 + m + dur;
                                                                            let end_str = format!("{:02}:{:02}", total_min / 60, total_min % 60);
                                                                            Some((other.time.clone(), end_str))
                                                                        })
                                                                        .collect();
                                                                    view! {
                                                                        <div class="form-group">
                                                                            <label>"選擇美容師"</label>
                                                                            <div style="display:flex;flex-wrap:wrap;gap:0.5rem;margin-top:0.4rem">
                                                                                <button
                                                                                    class=move || {
                                                                                        let g = grooming_items.get().get(idx).map(|r| r.groomer_id.clone()).unwrap_or_default();
                                                                                        if g.is_empty() { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                                    }
                                                                                    on:click=move |_| {
                                                                                        grooming_items.update(|items| {
                                                                                            if let Some(r) = items.get_mut(idx) { r.groomer_id = String::new(); }
                                                                                        });
                                                                                        save_draft();
                                                                                    }>"隨機分配"</button>
                                                                                {groomers.into_iter().map(|(gid, gname)| {
                                                                                    let gid_c = gid.clone();
                                                                                    let gid_c2 = gid.clone();
                                                                                    view! {
                                                                                        <button
                                                                                            class=move || {
                                                                                                let g = grooming_items.get().get(idx).map(|r| r.groomer_id.clone()).unwrap_or_default();
                                                                                                if g == gid_c { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                                            }
                                                                                            on:click=move |_| {
                                                                                                let gidc3 = gid_c2.clone();
                                                                                                grooming_items.update(|items| {
                                                                                                    if let Some(r) = items.get_mut(idx) {
                                                                                                        r.groomer_id = gidc3.clone();
                                                                                                        // 智能保留時段：若該美容師在此時段仍可預約則保留，否則清空
                                                                                                        if !r.time.is_empty() {
                                                                                                            let still_ok = r.slots.iter().any(|s| {
                                                                                                                s["groomerId"].as_i64().map(|n| n.to_string()).as_deref() == Some(gidc3.as_str())
                                                                                                                    && s["slotStart"].as_str() == Some(r.time.as_str())
                                                                                                                    && s["type"].as_str().unwrap_or("bookable") == "bookable"
                                                                                                            });
                                                                                                            if !still_ok { r.time = String::new(); }
                                                                                                        }
                                                                                                    }
                                                                                                });
                                                                                                save_draft();
                                                                                            }>{gname}</button>
                                                                                    }
                                                                                }).collect_view()}
                                                                            </div>
                                                                        </div>
                                                                        <div class="form-group">
                                                                            <label>"選擇時段"</label>
                                                                            <div style="display:flex;flex-wrap:wrap;gap:0.5rem;margin-top:0.4rem;align-items:center">
                                                                                {visible_slots.into_iter().map(|slot| {
                                                                                    let start = slot["slotStart"].as_str().unwrap_or("").to_string();
                                                                                    let end = slot["slotEnd"].as_str().unwrap_or("").to_string();
                                                                                    let mut slot_type = slot["type"].as_str().unwrap_or("bookable").to_string();
                                                                                    // 若 slot 仍是 bookable / buffer 但與本次其他 row 已選時段重疊 → 升級為 pet_conflict
                                                                                    let hits_cross_row = cross_row_busy.iter()
                                                                                        .any(|(bs, be)| start.as_str() < be.as_str() && end.as_str() > bs.as_str());
                                                                                    if hits_cross_row && (slot_type == "bookable" || slot_type == "buffer") {
                                                                                        slot_type = "pet_conflict".to_string();
                                                                                    }
                                                                                    let label = format!("{}–{}", start, end);
                                                                                    let slot_gid = slot["groomerId"].as_i64().unwrap_or(0).to_string();
                                                                                    match slot_type.as_str() {
                                                                                        "buffer" => view! { <span class="slot-buffer" title="消毒清潔時間">{label}</span> }.into_any(),
                                                                                        "booked" => view! { <button class="btn btn-sm slot-booked" disabled=true title="此時段已被預約">{label}</button> }.into_any(),
                                                                                        "pet_conflict" => {
                                                                                            let reason = if hits_cross_row {
                                                                                                "與本次預約另一項服務時段重疊".to_string()
                                                                                            } else {
                                                                                                slot["conflictReason"].as_str().unwrap_or("與其他服務時間衝突").to_string()
                                                                                            };
                                                                                            view! { <button class="btn btn-sm slot-pet-conflict" disabled=true title=reason>{label}</button> }.into_any()
                                                                                        },
                                                                                        _ => {
                                                                                            let st_c = start.clone();
                                                                                            let st_cmp = start.clone();
                                                                                            let gid_cmp = slot_gid.clone();
                                                                                            let gid_set = slot_gid.clone();
                                                                                            let is_sel = sel_time == start && (sel_gid.is_empty() || sel_gid == slot_gid);
                                                                                            view! {
                                                                                                <button
                                                                                                    class=move || if is_sel { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                                                    on:click=move |_| {
                                                                                                        let st_c2 = st_c.clone();
                                                                                                        let gid_set2 = gid_set.clone();
                                                                                                        grooming_items.update(|items| {
                                                                                                            if let Some(r) = items.get_mut(idx) {
                                                                                                                r.time = st_c2.clone();
                                                                                                                if r.groomer_id.is_empty() { r.groomer_id = gid_set2.clone(); }
                                                                                                            }
                                                                                                        });
                                                                                                        save_draft();
                                                                                                        let _ = (st_cmp.clone(), gid_cmp.clone());  // silence unused-warnings
                                                                                                    }>{label}</button>
                                                                                            }.into_any()
                                                                                        }
                                                                                    }
                                                                                }).collect_view()}
                                                                            </div>
                                                                            <div style="display:flex;gap:1rem;margin-top:0.6rem;font-size:0.78rem;color:var(--text-soft)">
                                                                                <span><span class="slot-legend slot-legend-avail"></span>"可預約"</span>
                                                                                <span><span class="slot-legend slot-legend-booked"></span>"已預約"</span>
                                                                                <span><span class="slot-legend slot-legend-pet-conflict"></span>"衝突"</span>
                                                                                <span><span class="slot-legend slot-legend-buffer"></span>"消毒清潔"</span>
                                                                            </div>
                                                                        </div>
                                                                    }.into_any()
                                                                }}
                                                            </div>
                                                        }
                                                    }).collect_view()}

                                                    // ── + 增加美容時段 (only for already-selected services) ──
                                                    {move || {
                                                        let sel = selected_service_items.get();
                                                        let svcs = services_list.get();
                                                        let g_choices: Vec<(i64, String, i64)> = svcs.iter().filter_map(|s| {
                                                            let id = s["id"].as_i64()?;
                                                            if !sel.contains(&id) { return None; }
                                                            if s["serviceType"].as_str() != Some("美容") { return None; }
                                                            Some((id,
                                                                s["name"].as_str().unwrap_or("").to_string(),
                                                                s["durationMin"].as_i64().unwrap_or(0)))
                                                        }).collect();
                                                        if g_choices.is_empty() { return view! { <span></span> }.into_any(); }
                                                        view! {
                                                            <div class="card" style="background:#f8fafc;border:1px dashed #cbd5e1">
                                                                <div style="font-weight:600;margin-bottom:0.4rem">"+ 增加美容時段"</div>
                                                                <div class="text-muted" style="font-size:0.8rem;margin-bottom:0.4rem">
                                                                    "選擇要加做的服務（已在 STEP 3 勾選）："
                                                                </div>
                                                                <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                                                    {g_choices.into_iter().map(|(id, name, dur)| {
                                                                        view! {
                                                                            <button class="btn btn-sm btn-secondary"
                                                                                on:click=move |_| add_grooming_row(id)>
                                                                                {format!("+ {} ({}min)", name, dur)}
                                                                            </button>
                                                                        }
                                                                    }).collect_view()}
                                                                </div>
                                                            </div>
                                                        }.into_any()
                                                    }}
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}


                                        <div class="form-group" style="margin-top:0.5rem">
                                            <label>"備註 "<span class="optional-tag">"（選填）"</span></label>
                                            <textarea rows="2"
                                                prop:value=move || notes.get()
                                                on:input=move |e| { notes.set(event_target_value(&e)); save_draft(); }>
                                            </textarea>
                                        </div>

                                        <button class="btn btn-primary w-full"
                                            disabled=move || {
                                                let bt2 = booking_type.get();
                                                // Grooming: must have ≥1 item AND every row has date+time filled
                                                let g_items = grooming_items.get();
                                                let grooming_ok = !bt2.contains("美容")
                                                    || (!g_items.is_empty() && g_items.iter().all(|it| !it.date.is_empty() && !it.time.is_empty()));
                                                let lodging_ok = !bt2.contains("旅宿")
                                                    || (!check_in_at.get().is_empty() && !check_out_at.get().is_empty());
                                                !grooming_ok || !lodging_ok
                                            }
                                            on:click=move |_| {
                                                let bt2 = booking_type.get();
                                                let g_items = grooming_items.get();
                                                if bt2.contains("美容") {
                                                    if g_items.is_empty() {
                                                        error.set("請至少安排一筆美容時段".to_string()); return;
                                                    }
                                                    for (i, it) in g_items.iter().enumerate() {
                                                        if it.date.is_empty() || it.time.is_empty() {
                                                            error.set(format!("第 {} 筆美容時段尚未選擇日期或時段", i + 1));
                                                            return;
                                                        }
                                                    }
                                                }
                                                if bt2.contains("旅宿") && (check_in_at.get().is_empty() || check_out_at.get().is_empty()) {
                                                    error.set("請填寫入住與退房時間".to_string()); return;
                                                }
                                                error.set(String::new());
                                                // 多寵物：進 confirm 前先計算副寵物的排程
                                                compute_pet_plans();
                                                go_step("confirm");
                                            }>"下一步：確認預約 →"</button>
                                    </div>
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        // ── STEP 4: service items ─────────────────────────────
                        {move || if step.get() == "items" {
                            view! {
                                <div>
                                    <div style="display:flex;align-items:center;gap:0.75rem;margin-bottom:0.75rem">
                                        <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                            let pl = pets.get();
                                            if pl.len() <= 1 { go_step("service"); } else { go_step("pet"); }
                                        }>"← 上一步"</button>
                                        <div class="section-title" style="margin:0">"選擇服務項目"</div>
                                    </div>
                                    <div class="card">
                                        {move || {
                                            let svcs = services_list.get();
                                            if svcs.is_empty() {
                                                return view! { <div class="text-muted">"載入服務項目中..."</div> }.into_any();
                                            }
                                            let bt = booking_type.get();
                                            let show_lodging  = bt == "旅宿" || bt == "旅宿+美容";
                                            let show_grooming = bt == "美容" || bt == "旅宿+美容";
                                            let lodging_svcs: Vec<_>  = svcs.iter().filter(|s| s["serviceType"].as_str() == Some("旅宿")).cloned().collect();
                                            let grooming_svcs: Vec<_> = svcs.iter().filter(|s| s["serviceType"].as_str() == Some("美容")).cloned().collect();
                                            view! {
                                                <div>
                                                    {if show_lodging {
                                                        view! {
                                                            <div class="service-section">
                                                                <div class="rule-display-title">"旅宿項目（單選）"</div>
                                                                {lodging_svcs.into_iter().map(|s| {
                                                                    let id = s["id"].as_i64().unwrap_or(0);
                                                                    let name = s["name"].as_str().unwrap_or("").to_string();
                                                                    let price = s["price"].as_i64().unwrap_or(0);
                                                                    view! {
                                                                        <label class="service-item-row">
                                                                            <input type="radio" name="lodging_pick"
                                                                                prop:checked=move || selected_service_items.get().contains(&id)
                                                                                on:change=move |_| pick_single_service(id, "旅宿") />
                                                                            <span class="service-item-name">{name}</span>
                                                                            <span class="service-item-type">"旅宿"</span>
                                                                            <span class="service-item-price">{format!("${}/晚", price)}</span>
                                                                        </label>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                        }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}
                                                    {if show_grooming {
                                                        view! {
                                                            <div class="service-section" style="margin-top:1rem">
                                                                <div class="rule-display-title">"美容項目（可複選）"</div>
                                                                <div class="text-muted" style="font-size:0.78rem;margin-bottom:0.4rem">
                                                                    "勾選後，下一步可逐筆指定日期、時段、美容師。同一個服務若想做多次可在下一步點「+ 增加美容時段」。"
                                                                </div>
                                                                {grooming_svcs.into_iter().map(|s| {
                                                                    let id = s["id"].as_i64().unwrap_or(0);
                                                                    let name = s["name"].as_str().unwrap_or("").to_string();
                                                                    let price = s["price"].as_i64().unwrap_or(0);
                                                                    let dur = s["durationMin"].as_i64().unwrap_or(0);
                                                                    view! {
                                                                        <label class="service-item-row">
                                                                            <input type="checkbox"
                                                                                prop:checked=move || selected_service_items.get().contains(&id)
                                                                                on:change=move |_| toggle_grooming_service(id) />
                                                                            <span class="service-item-name">{name}</span>
                                                                            <span class="service-item-type">{format!("美容 · {}min", dur)}</span>
                                                                            <span class="service-item-price">{format!("${}", price)}</span>
                                                                        </label>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                        }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}
                                                </div>
                                            }.into_any()
                                        }}
                                        {move || if total_fee() > 0 {
                                            view! {
                                                <div class="fee-breakdown">
                                                    <div class="rule-display-title">"費用明細"</div>
                                                    {move || services_list.get().iter()
                                                        .filter(|s| selected_service_items.get().contains(&s["id"].as_i64().unwrap_or(-1)))
                                                        .map(|s| {
                                                            let name = s["name"].as_str().unwrap_or("").to_string();
                                                            let price = s["price"].as_i64().unwrap_or(0);
                                                            view! {
                                                                <div class="fee-row">
                                                                    <span>{name}</span>
                                                                    <span>{format!("${}", price)}</span>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    <div class="fee-row fee-total">
                                                        <span>"合計"</span>
                                                        <span>{move || format!("${}", total_fee())}</span>
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}

                                        <button class="btn btn-primary w-full"
                                            on:click=move |_| {
                                                let bt = booking_type.get();
                                                let svcs = services_list.get();
                                                let sel = selected_service_items.get();
                                                let has_lodging = sel.iter().any(|sid| {
                                                    svcs.iter().find(|s| s["id"].as_i64() == Some(*sid))
                                                        .and_then(|s| s["serviceType"].as_str()) == Some("旅宿")
                                                });
                                                let has_grooming = sel.iter().any(|sid| {
                                                    svcs.iter().find(|s| s["id"].as_i64() == Some(*sid))
                                                        .and_then(|s| s["serviceType"].as_str()) == Some("美容")
                                                });
                                                let need_lodging  = bt == "旅宿" || bt == "旅宿+美容";
                                                let need_grooming = bt == "美容" || bt == "旅宿+美容";
                                                if need_lodging && !has_lodging {
                                                    error.set("請選擇一項旅宿服務".to_string()); return;
                                                }
                                                if need_grooming && !has_grooming {
                                                    error.set("請選擇一項美容服務".to_string()); return;
                                                }
                                                error.set(String::new());
                                                // Reset any stale slot selection since duration may have changed
                                                selected_date.set(String::new());
                                                service_at.set(String::new());
                                                available_slots.set(vec![]);
                                                go_step("date");
                                            }>"下一步：選擇時段 →"</button>
                                    </div>
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                        // ── STEP 5: confirm ───────────────────────────────────
                        {move || if step.get() == "confirm" {
                            let pet_ids = selected_pet_ids.get();
                            let all_pets = pets.get();
                            let selected_pet_names: Vec<String> = all_pets.iter()
                                .filter(|p| p["id"].as_i64().map(|i| pet_ids.contains(&i.to_string())).unwrap_or(false))
                                .map(|p| {
                                    let n = p["name"].as_str().unwrap_or("");
                                    let t = p["petType"].as_str().unwrap_or("");
                                    format!("{} ({})", n, t)
                                })
                                .collect();
                            let pet_count = pet_ids.len();
                            let bt = booking_type.get();
                            view! {
                                <div>
                                    <div style="display:flex;align-items:center;gap:0.75rem;margin-bottom:0.75rem">
                                        <button class="btn btn-sm btn-secondary" on:click=move |_| go_step("date")>"← 上一步"</button>
                                        <div class="section-title" style="margin:0">"確認預約資訊"</div>
                                    </div>
                                    {if pet_count >= 2 {
                                        view! {
                                            <div class="alert alert-info" style="margin-bottom:0.75rem;font-size:0.9rem">
                                                {format!("將為 {} 隻寵物建立 {} 筆預約（相同服務內容）", pet_count, pet_count)}
                                            </div>
                                        }.into_any()
                                    } else { view! { <span></span> }.into_any() }}
                                    <div class="card">
                                        <div class="confirm-row"><span class="confirm-label">"服務類型"</span><span>{bt.clone()}</span></div>
                                        <div class="confirm-row"><span class="confirm-label">{if pet_count >= 2 { "預約寵物" } else { "預約寵物" }}</span><span>{selected_pet_names.join("、")}</span></div>
                                        {if bt.contains("旅宿") {
                                            let nights = lodging_nights();
                                            let lodging_name = {
                                                let sel = selected_service_items.get();
                                                services_list.get().iter()
                                                    .find(|s| sel.contains(&s["id"].as_i64().unwrap_or(-1))
                                                        && s["serviceType"].as_str() == Some("旅宿"))
                                                    .and_then(|s| s["name"].as_str()).unwrap_or("").to_string()
                                            };
                                            view! {
                                                <div>
                                                    <div class="confirm-row"><span class="confirm-label">"住宿方案"</span><span>{format!("{}（{} 晚）", lodging_name, nights)}</span></div>
                                                    <div class="confirm-row"><span class="confirm-label">"入住時間"</span><span>{check_in_at.get()}</span></div>
                                                    <div class="confirm-row"><span class="confirm-label">"退房時間"</span><span>{check_out_at.get()}</span></div>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                        {move || if bt.contains("美容") {
                                            let items = grooming_items.get();
                                            let svcs = services_list.get();
                                            let plans = pet_plans.get();
                                            let ids_local = selected_pet_ids.get();
                                            let pets_local = pets.get();
                                            let render_rows = |rows: Vec<GroomingItem>, svcs: &Vec<Value>, owner_pid: String| {
                                                rows.into_iter().enumerate().map(|(i, it)| {
                                                    let svc = svcs.iter().find(|s| s["id"].as_i64() == Some(it.service_id));
                                                    let sname = svc.and_then(|s| s["name"].as_str()).unwrap_or("").to_string();
                                                    let dur   = svc.and_then(|s| s["durationMin"].as_i64()).unwrap_or(0);
                                                    let groomer_label = if it.groomer_id.is_empty() {
                                                        "隨機分配".to_string()
                                                    } else {
                                                        it.slots.iter()
                                                            .find(|s| s["groomerId"].as_i64().map(|n| n.to_string()) == Some(it.groomer_id.clone()))
                                                            .and_then(|s| s["groomerName"].as_str())
                                                            .unwrap_or("指定美容師").to_string()
                                                    };
                                                    let pid_for_btn = owner_pid.clone();
                                                    let adjust_btn = view! {
                                                        <button class="btn btn-sm btn-secondary"
                                                            style="margin-left:0.5rem;padding:0.2rem 0.6rem;font-size:0.78rem"
                                                            on:click=move |_| open_adjust(pid_for_btn.clone(), i)>
                                                            "調整"
                                                        </button>
                                                    };
                                                    if it.time.is_empty() {
                                                        view! {
                                                            <div style="font-size:0.88rem;color:#c2410c;font-weight:600;display:flex;align-items:center">
                                                                <span>{format!("第 {} 筆：{} ({}min) · {} · 無法自動排程，請手動設定", i + 1, sname, dur, it.date)}</span>
                                                                {adjust_btn}
                                                            </div>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div style="font-size:0.88rem;display:flex;align-items:center">
                                                                <span>{format!("第 {} 筆：{} ({}min) · {} {} · {}", i + 1, sname, dur, it.date, it.time, groomer_label)}</span>
                                                                {adjust_btn}
                                                            </div>
                                                        }.into_any()
                                                    }
                                                }).collect_view()
                                            };
                                            view! {
                                                <div class="confirm-row" style="align-items:flex-start">
                                                    <span class="confirm-label">"美容時段"</span>
                                                    <div style="display:flex;flex-direction:column;gap:0.6rem;flex:1">
                                                        // 主寵物
                                                        {
                                                            let main_name = pets_local.iter()
                                                                .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(ids_local.first().cloned().unwrap_or_default()))
                                                                .and_then(|p| p["name"].as_str()).unwrap_or("").to_string();
                                                            let prefix = if ids_local.len() >= 2 {
                                                                view! { <div style="font-weight:700;color:var(--sage-dark);font-size:0.85rem">{format!("🐾 {}", main_name)}</div> }.into_any()
                                                            } else { view! { <span></span> }.into_any() };
                                                            view! { <div>{prefix}{render_rows(items.clone(), &svcs, String::new())}</div> }
                                                        }
                                                        // 副寵物
                                                        {
                                                            ids_local.iter().skip(1).map(|sub_pid| {
                                                                let sub_name = pets_local.iter()
                                                                    .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(sub_pid.clone()))
                                                                    .and_then(|p| p["name"].as_str()).unwrap_or("").to_string();
                                                                let rows = plans.get(sub_pid).cloned().unwrap_or_default();
                                                                let pid_owned = sub_pid.clone();
                                                                view! {
                                                                    <div>
                                                                        <div style="font-weight:700;color:var(--sage-dark);font-size:0.85rem">
                                                                            {format!("🐾 {}", sub_name)}
                                                                        </div>
                                                                        {render_rows(rows, &svcs, pid_owned)}
                                                                    </div>
                                                                }
                                                            }).collect_view()
                                                        }
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                        <div class="confirm-row fee-total">
                                            <span class="confirm-label">"預估費用"</span>
                                            <span>{move || format!("${}", total_fee())}</span>
                                        </div>
                                        {move || if !notes.get().is_empty() {
                                            view! {
                                                <div class="confirm-row"><span class="confirm-label">"備註"</span><span>{notes.get()}</span></div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}

                                        <button class="btn btn-primary w-full"
                                            disabled=move || loading.get()
                                            on:click=do_submit>
                                            {move || if loading.get() { "送出中..." } else { "確認送出預約" }}
                                        </button>
                                    </div>
                                </div>
                            }.into_any()
                        } else { view! { <span></span> }.into_any() }}

                    </div>
                }.into_any()
            }}

            // ── SHEETS / MODALS ──────────────────────────────────────────────
            // "add_pet" renders as a center-modal (per UX request); other sheets keep the bottom-sheet style.
            {move || if !sheet.get().is_empty() {
                let is_center = sheet.get() == "add_pet";
                let overlay_cls = if is_center { "center-modal-overlay" } else { "bottom-sheet-overlay" };
                let panel_cls   = if is_center { "center-modal" } else { "bottom-sheet" };
                view! {
                    <div class=overlay_cls on:click=move |_| sheet.set(String::new())>
                        <div class=panel_cls on:click=move |e: web_sys::MouseEvent| e.stop_propagation()>
                            {if is_center {
                                view! { <span></span> }.into_any()
                            } else {
                                view! { <div class="bottom-sheet-handle"></div> }.into_any()
                            }}

                            // ── add pet sheet ────────────────────────────────
                            {move || if sheet.get() == "add_pet" {
                                view! {
                                    <div>
                                        <div class="card-title">"新增寵物"</div>
                                        {move || if !qs_error.get().is_empty() {
                                            view! { <div class="alert alert-error">{qs_error.get()}</div> }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                        <div class="form-group">
                                            <label>"名字 *"</label>
                                            <input type="text" placeholder="寵物名字"
                                                prop:value=move || qs_name.get()
                                                on:input=move |e| qs_name.set(event_target_value(&e)) />
                                        </div>
                                        <div class="form-group">
                                            <label>"種類 *"</label>
                                            <select on:change=move |e| qs_type.set(event_target_value(&e))>
                                                {["狗","貓","兔子","鳥","魚","其他"].iter().map(|t| {
                                                    view! { <option value=*t selected=move || qs_type.get() == *t>{*t}</option> }
                                                }).collect_view()}
                                            </select>
                                        </div>
                                        <div class="grid-2">
                                            <div class="form-group">
                                                <label>"品種 "<span class="optional-tag">"（選填）"</span></label>
                                                {move || {
                                                    let cur_type = qs_type.get();
                                                    let opts = breeds_for(&cur_type);
                                                    let cur_breed = qs_breed.get();
                                                    // 選「其他」時 breed 設為空格作為 sentinel；用 is_empty（非 trim）才能讓輸入框出現
let is_other = !cur_breed.is_empty() && !opts.contains(&cur_breed.as_str());
                                                    let select_val = if cur_breed.is_empty() { String::new() } else if is_other { "__other__".to_string() } else { cur_breed.clone() };
                                                    view! {
                                                        <select on:change=move |e| {
                                                            let v = event_target_value(&e);
                                                            if v == "__other__" { qs_breed.set(" ".to_string()); }
                                                            else { qs_breed.set(v); }
                                                        }>
                                                            <option value="" selected=select_val.is_empty()>"-- 請選擇 --"</option>
                                                            {opts.iter().map(|b| {
                                                                let sel = &select_val == b;
                                                                view! { <option value={*b} selected=sel>{*b}</option> }
                                                            }).collect_view()}
                                                            <option value="__other__" selected=is_other>"其他（手動輸入）"</option>
                                                        </select>
                                                        {if is_other {
                                                            view! {
                                                                <input type="text" placeholder="請輸入品種" style="margin-top:0.3rem"
                                                                    prop:value=move || qs_breed.get().trim_start().to_string()
                                                                    on:input=move |e| qs_breed.set(event_target_value(&e)) />
                                                            }.into_any()
                                                        } else { view! { <span></span> }.into_any() }}
                                                    }
                                                }}
                                            </div>
                                            <div class="form-group">
                                                <label>"年齡 "<span class="optional-tag">"（選填）"</span></label>
                                                <input type="number" placeholder="歲" min="1"
                                                    prop:value=move || qs_age.get()
                                                    on:input=move |e| qs_age.set(event_target_value(&e)) />
                                            </div>
                                        </div>
                                        <div class="btn-group">
                                            <button class="btn btn-primary" on:click=do_quick_add_pet>"新增"</button>
                                            <button class="btn btn-secondary" on:click=move |_| sheet.set(String::new())>"取消"</button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}

                            // ── switch pet sheet ─────────────────────────────
                            {move || if sheet.get() == "switch_pet" {
                                view! {
                                    <div>
                                        <div class="card-title">"切換寵物"</div>
                                        <div class="pet-card-grid">
                                            {move || pets.get().iter().map(|p| {
                                                let pid = p["id"].as_i64().unwrap_or(0).to_string();
                                                let pname = p["name"].as_str().unwrap_or("").to_string();
                                                let ptype = p["petType"].as_str().unwrap_or("").to_string();
                                                let pbreed = p["breed"].as_str().unwrap_or("").to_string();
                                                let photo = media_url(p["photoUrl"].as_str().unwrap_or(""));
                                                let icon_src = if photo.is_empty() { breed_image(&ptype, &pbreed).to_string() } else { photo };
                                                let pid2 = pid.clone();
                                                view! {
                                                    <div class="pet-card"
                                                        class:selected=move || selected_pet_id.get() == pid2
                                                        on:click={
                                                            let pid3 = pid.clone();
                                                            move |_| {
                                                                selected_pet_id.set(pid3.clone());
                                                                load_service_items();
                                                                save_draft();
                                                                sheet.set(String::new());
                                                            }
                                                        }>
                                                        <img src=icon_src style="width:72px;height:72px;border-radius:50%;object-fit:cover;margin-bottom:0.5rem" />
                                                        <div class="pet-card-name">{pname}</div>
                                                        <div class="pet-card-type">{ptype}</div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                        <button class="btn btn-secondary w-full" on:click=move |_| sheet.set(String::new())>"取消"</button>
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}

                            // ── switch to new pet prompt ──────────────────────
                            {move || if sheet.get() == "switch_to_new" {
                                let new_id = pending_new_pet_id.get();
                                let new_name = pets.get().iter()
                                    .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(new_id.clone()))
                                    .and_then(|p| p["name"].as_str().map(|s| s.to_string()))
                                    .unwrap_or_default();
                                view! {
                                    <div>
                                        <div class="card-title">"寵物已新增！"</div>
                                        <p style="color:var(--text-mid);margin-bottom:1rem">
                                            {format!("是否改選擇「{}」進行預約？", new_name)}
                                        </p>
                                        <div class="btn-group">
                                            <button class="btn btn-primary" on:click={
                                                let nid = pending_new_pet_id.get();
                                                move |_| {
                                                    selected_pet_id.set(nid.clone());
                                                    load_service_items();
                                                    save_draft();
                                                    sheet.set(String::new());
                                                }
                                            }>{format!("改選「{}」", new_name)}</button>
                                            <button class="btn btn-secondary" on:click=move |_| sheet.set(String::new())>"繼續原本的選擇"</button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}

                            // ── different species confirm ─────────────────────
                            // ── adjust sheet：在 confirm 頁針對某筆 grooming row 調整日期 / 美容師 / 時段 ──
                            {move || if sheet.get() == "adjust" {
                                let pid = adjust_pet_id.get();
                                let row_idx = adjust_row_idx.get();
                                let owner_name = if pid.is_empty() {
                                    let main = selected_pet_ids.get().first().cloned().unwrap_or_default();
                                    pets.get().iter()
                                        .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(main.clone()))
                                        .and_then(|p| p["name"].as_str().map(String::from))
                                        .unwrap_or_default()
                                } else {
                                    pets.get().iter()
                                        .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(pid.clone()))
                                        .and_then(|p| p["name"].as_str().map(String::from))
                                        .unwrap_or_default()
                                };
                                let svc_name = services_list.get().iter()
                                    .find(|s| s["id"].as_i64() == Some(row_service_id_at(row_idx)))
                                    .and_then(|s| s["name"].as_str().map(String::from))
                                    .unwrap_or_default();
                                view! {
                                    <div>
                                        <div class="card-title">{format!("調整 {} 的「{}」", owner_name, svc_name)}</div>
                                        // 日期
                                        <div class="form-group">
                                            <label>"日期"</label>
                                            <input type="date"
                                                prop:value=move || adjust_date.get()
                                                on:input=move |e| {
                                                    let d = event_target_value(&e);
                                                    adjust_date.set(d);
                                                    adjust_time.set(String::new());
                                                    adjust_groomer_id.set(String::new());
                                                    reload_adjust_slots();
                                                } />
                                        </div>
                                        // 美容師選擇
                                        <div class="form-group">
                                            <label>"美容師"</label>
                                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem;margin-top:0.3rem">
                                                <button
                                                    class=move || if adjust_groomer_id.get().is_empty() { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                    on:click=move |_| { adjust_groomer_id.set(String::new()); }>
                                                    "隨機分配"
                                                </button>
                                                {move || {
                                                    let slots = adjust_slots.get();
                                                    let mut seen: Vec<String> = vec![];
                                                    let mut groomers: Vec<(String, String)> = vec![];
                                                    for s in &slots {
                                                        let gid = s["groomerId"].as_i64().unwrap_or(0).to_string();
                                                        let gname = s["groomerName"].as_str().unwrap_or("").to_string();
                                                        if !seen.contains(&gid) { seen.push(gid.clone()); groomers.push((gid, gname)); }
                                                    }
                                                    groomers.into_iter().map(|(gid, gname)| {
                                                        let gid_c = gid.clone();
                                                        let gid_c2 = gid.clone();
                                                        view! {
                                                            <button
                                                                class=move || if adjust_groomer_id.get() == gid_c { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                on:click=move |_| {
                                                                    adjust_groomer_id.set(gid_c2.clone());
                                                                    // 切換美容師若原時段不再 bookable 則清空
                                                                    let t = adjust_time.get();
                                                                    if !t.is_empty() {
                                                                        let still_ok = adjust_slots.get().iter().any(|s| {
                                                                            s["groomerId"].as_i64().map(|n| n.to_string()).as_deref() == Some(gid_c2.as_str())
                                                                                && s["slotStart"].as_str() == Some(t.as_str())
                                                                                && s["type"].as_str().unwrap_or("bookable") == "bookable"
                                                                        });
                                                                        if !still_ok { adjust_time.set(String::new()); }
                                                                    }
                                                                }>{gname}</button>
                                                        }
                                                    }).collect_view()
                                                }}
                                            </div>
                                        </div>
                                        // 時段
                                        <div class="form-group">
                                            <label>"時段"</label>
                                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem;margin-top:0.3rem">
                                                {move || {
                                                    let slots = adjust_slots.get();
                                                    let sel_gid = adjust_groomer_id.get();
                                                    let sel_time = adjust_time.get();
                                                    let visible: Vec<Value> = slots.iter().filter(|s|
                                                        sel_gid.is_empty() || s["groomerId"].as_i64().map(|n| n.to_string()).as_deref() == Some(sel_gid.as_str())
                                                    ).cloned().collect();
                                                    if visible.is_empty() {
                                                        return view! { <div class="text-muted" style="font-size:0.85rem">"此日無可用時段"</div> }.into_any();
                                                    }
                                                    // Cross-row 衝突區段：同寵物其他 row 在同 date 已選的時段
                                                    let cur_pid = adjust_pet_id.get();
                                                    let cur_row_idx = adjust_row_idx.get();
                                                    let cur_date = adjust_date.get();
                                                    let svcs_dur = services_list.get();
                                                    let make_busy = |date: &str, time: &str, sid: i64| -> Option<(String, String)> {
                                                        if date != cur_date || time.is_empty() { return None; }
                                                        let dur = svcs_dur.iter()
                                                            .find(|s| s["id"].as_i64() == Some(sid))
                                                            .and_then(|s| s["durationMin"].as_i64())
                                                            .unwrap_or(0);
                                                        if dur <= 0 { return None; }
                                                        let parts: Vec<&str> = time.split(':').collect();
                                                        if parts.len() != 2 { return None; }
                                                        let h: i64 = parts[0].parse().ok()?;
                                                        let m: i64 = parts[1].parse().ok()?;
                                                        let total = h * 60 + m + dur;
                                                        Some((time.to_string(), format!("{:02}:{:02}", total / 60, total % 60)))
                                                    };
                                                    let cross_row_busy: Vec<(String, String)> = if cur_pid.is_empty() {
                                                        // 主寵物：拿 grooming_items 其他 row
                                                        grooming_items.get().iter().enumerate()
                                                            .filter(|(j, _)| *j != cur_row_idx)
                                                            .filter_map(|(_, r)| make_busy(&r.date, &r.time, r.service_id))
                                                            .collect()
                                                    } else {
                                                        // 副寵物：拿同寵物的 pet_plans 其他 row
                                                        pet_plans.get().get(&cur_pid)
                                                            .map(|rows| rows.iter().enumerate()
                                                                .filter(|(j, _)| *j != cur_row_idx)
                                                                .filter_map(|(_, r)| make_busy(&r.date, &r.time, r.service_id))
                                                                .collect())
                                                            .unwrap_or_default()
                                                    };
                                                    let nodes = visible.into_iter().map(|s| {
                                                        let start = s["slotStart"].as_str().unwrap_or("").to_string();
                                                        let end = s["slotEnd"].as_str().unwrap_or("").to_string();
                                                        let mut slot_type = s["type"].as_str().unwrap_or("bookable").to_string();
                                                        let hits_cross_row = cross_row_busy.iter()
                                                            .any(|(bs, be)| start.as_str() < be.as_str() && end.as_str() > bs.as_str());
                                                        if hits_cross_row && (slot_type == "bookable" || slot_type == "buffer") {
                                                            slot_type = "pet_conflict".to_string();
                                                        }
                                                        let label = format!("{}–{}", start, end);
                                                        let slot_gid = s["groomerId"].as_i64().unwrap_or(0).to_string();
                                                        match slot_type.as_str() {
                                                            "buffer" => view! { <span class="slot-buffer" title="消毒清潔時間">{label}</span> }.into_any(),
                                                            "booked" => view! { <button class="btn btn-sm slot-booked" disabled=true title="此時段已被預約">{label}</button> }.into_any(),
                                                            "pet_conflict" => {
                                                                let reason = if hits_cross_row {
                                                                    "與本次預約另一項服務時段重疊".to_string()
                                                                } else {
                                                                    s["conflictReason"].as_str().unwrap_or("與其他服務時間衝突").to_string()
                                                                };
                                                                view! { <button class="btn btn-sm slot-pet-conflict" disabled=true title=reason>{label}</button> }.into_any()
                                                            },
                                                            _ => {
                                                                let st_c = start.clone();
                                                                let gid_set = slot_gid.clone();
                                                                let is_sel = sel_time == start && (sel_gid.is_empty() || sel_gid == slot_gid);
                                                                view! {
                                                                    <button
                                                                        class=move || if is_sel { "btn btn-sm btn-primary" } else { "btn btn-sm" }
                                                                        on:click=move |_| {
                                                                            adjust_time.set(st_c.clone());
                                                                            if adjust_groomer_id.get_untracked().is_empty() {
                                                                                adjust_groomer_id.set(gid_set.clone());
                                                                            }
                                                                        }>{label}</button>
                                                                }.into_any()
                                                            }
                                                        }
                                                    }).collect_view();
                                                    view! { <div>{nodes}</div> }.into_any()
                                                }}
                                            </div>
                                            <div style="display:flex;gap:1rem;margin-top:0.6rem;font-size:0.78rem;color:var(--text-soft);flex-wrap:wrap">
                                                <span><span class="slot-legend slot-legend-avail"></span>"可預約"</span>
                                                <span><span class="slot-legend slot-legend-booked"></span>"已預約"</span>
                                                <span><span class="slot-legend slot-legend-pet-conflict"></span>"衝突"</span>
                                                <span><span class="slot-legend slot-legend-buffer"></span>"消毒清潔"</span>
                                            </div>
                                        </div>
                                        <div class="btn-group" style="flex-direction:column;gap:0.5rem;margin-top:1rem">
                                            <button class="btn btn-primary"
                                                disabled=move || adjust_date.get().is_empty() || adjust_time.get().is_empty()
                                                on:click=move |_| {
                                                    let was_main = apply_adjust();
                                                    if was_main { compute_pet_plans(); }
                                                }>
                                                "儲存"
                                            </button>
                                            <button class="btn btn-secondary"
                                                on:click=move |_| sheet.set(String::new())>
                                                "取消"
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}

                            {move || if sheet.get() == "diff_species_confirm" {
                                let new_id = pending_new_pet_id.get();
                                let new_pet = pets.get().into_iter()
                                    .find(|p| p["id"].as_i64().map(|i| i.to_string()) == Some(new_id.clone()));
                                let new_name = new_pet.as_ref().and_then(|p| p["name"].as_str().map(|s| s.to_string())).unwrap_or_default();
                                let new_type = new_pet.as_ref().and_then(|p| p["petType"].as_str().map(|s| s.to_string())).unwrap_or_default();
                                let old_name = selected_pet_info()
                                    .and_then(|p| p["name"].as_str().map(|s| s.to_string()))
                                    .unwrap_or_default();
                                view! {
                                    <div>
                                        <div class="card-title">"你新增了一隻不同種類的寵物"</div>
                                        <p style="color:var(--text-mid);margin-bottom:1rem;line-height:1.6">
                                            "不同寵物種類可預約的服務與時間可能不同！"<br/>
                                            "請選擇要使用的寵物進行預約："
                                        </p>
                                        <div class="btn-group" style="flex-direction:column">
                                            <button class="btn btn-primary" on:click={
                                                let nid = pending_new_pet_id.get();
                                                move |_| {
                                                    selected_pet_id.set(nid.clone());
                                                    load_service_items();
                                                    save_draft();
                                                    sheet.set(String::new());
                                                }
                                            }>{format!("選擇新寵物「{}」（{}）", new_name, new_type)}</button>
                                            <button class="btn btn-secondary" on:click=move |_| sheet.set(String::new())>
                                                {format!("繼續使用「{}」", old_name)}
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}

                        </div>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}
        </div>
    }
}

#[component]
fn MyPets(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let pets: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    // "add" | "edit:<id>" | "sn:<id>" | ""
    let panel: RwSignal<String> = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    // New pet fields
    let pet_name = RwSignal::new(String::new());
    let pet_type = RwSignal::new("狗".to_string());
    let breed = RwSignal::new(String::new());
    let age = RwSignal::new(String::new());
    let vaccine_info = RwSignal::new(String::new());
    let add_photo_file: RwSignal<Option<web_sys::File>> = RwSignal::new(None);
    let add_photo_preview = RwSignal::new(String::new());

    // Edit pet fields
    let edit_name = RwSignal::new(String::new());
    let edit_pet_type = RwSignal::new(String::new());
    let edit_breed = RwSignal::new(String::new());
    let edit_age = RwSignal::new(String::new());
    let edit_vaccine = RwSignal::new(String::new());
    let editing_pet_id = RwSignal::new(0i64);

    // Special needs fields
    let sn_diet = RwSignal::new(String::new());
    let sn_med_name = RwSignal::new(String::new());
    let sn_med_dose = RwSignal::new(String::new());
    let sn_med_freq = RwSignal::new(String::new());
    let sn_behavior = RwSignal::new(String::new());
    let sn_group = RwSignal::new(String::new()); // "true"/"false"/""
    let sn_temp = RwSignal::new(String::new());
    let sn_humidity = RwSignal::new(String::new());
    let sn_env_notes = RwSignal::new(String::new());
    let sn_pet_id = RwSignal::new(0i64);

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/pets").await {
                pets.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let open_edit = move |p: &Value| {
        editing_pet_id.set(p["id"].as_i64().unwrap_or(0));
        edit_name.set(p["name"].as_str().unwrap_or("").to_string());
        edit_pet_type.set(p["petType"].as_str().unwrap_or("").to_string());
        edit_breed.set(p["breed"].as_str().unwrap_or("").to_string());
        edit_age.set(p["age"].as_i64().map(|a| a.to_string()).unwrap_or_default());
        edit_vaccine.set(p["vaccineInfo"].as_str().unwrap_or("").to_string());
        panel.set(format!("edit:{}", p["id"].as_i64().unwrap_or(0)));
        error.set(String::new()); msg.set(String::new());
    };

    let open_sn = move |p: &Value| {
        let pid = p["id"].as_i64().unwrap_or(0);
        sn_pet_id.set(pid);
        panel.set(format!("sn:{}", pid));
        error.set(String::new()); msg.set(String::new());
        // Load existing special needs
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>(&format!("/pets/{}/special-needs", pid)).await {
                sn_diet.set(v["dietNotes"].as_str().unwrap_or("").to_string());
                sn_med_name.set(v["medicationName"].as_str().unwrap_or("").to_string());
                sn_med_dose.set(v["medicationDose"].as_str().unwrap_or("").to_string());
                sn_med_freq.set(v["medicationFrequency"].as_str().unwrap_or("").to_string());
                sn_behavior.set(v["behaviorNotes"].as_str().unwrap_or("").to_string());
                sn_group.set(v["canGroupHousing"].as_bool().map(|b| if b { "true" } else { "false" }).unwrap_or("").to_string());
                sn_temp.set(v["envTempPref"].as_str().unwrap_or("").to_string());
                sn_humidity.set(v["envHumidityPref"].as_str().unwrap_or("").to_string());
                sn_env_notes.set(v["envEnrichmentNotes"].as_str().unwrap_or("").to_string());
            }
        });
    };

    let do_add = move |_| {
        msg.set(String::new());
        let nm = pet_name.get();
        if nm.is_empty() { error.set("請填寫寵物名稱".to_string()); return; }
        let age_val = age.get();
        if !age_val.is_empty() {
            if age_val.parse::<u32>().map(|a| a == 0).unwrap_or(true) {
                error.set("年齡須為正整數".to_string()); return;
            }
        }
        let photo_file = add_photo_file.get();
        spawn_local(async move {
            let body = json!({
                "name": nm,
                "pet_type": pet_type.get(),
                "breed": breed.get(),
                "age": age.get().parse::<u32>().ok(),
                "vaccine_info": vaccine_info.get(),
            });
            match api::post::<_, Value>("/pets", &body).await {
                Ok(resp) => {
                    if let Some(file) = photo_file {
                        if let Some(pet_id) = resp["petId"].as_i64() {
                            let _ = api::upload_photo(&format!("/pets/{}/photo", pet_id), file).await;
                        }
                    }
                    error.set(String::new());
                    msg.set("寵物已新增".to_string());
                    panel.set(String::new());
                    pet_name.set(String::new()); breed.set(String::new());
                    age.set(String::new()); vaccine_info.set(String::new());
                    add_photo_file.set(None); add_photo_preview.set(String::new());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    let do_edit = move |_| {
        msg.set(String::new());
        let pid = editing_pet_id.get();
        let age_val = edit_age.get();
        if !age_val.is_empty() {
            if age_val.parse::<u32>().map(|a| a == 0).unwrap_or(true) {
                error.set("年齡須為正整數".to_string()); return;
            }
        }
        spawn_local(async move {
            let body = json!({
                "name": edit_name.get(),
                "breed": edit_breed.get().trim().to_string(),
                "age": edit_age.get().parse::<u32>().ok(),
                "vaccine_info": edit_vaccine.get(),
            });
            match api::put::<_, Value>(&format!("/pets/{}", pid), &body).await {
                Ok(_) => { error.set(String::new()); msg.set("寵物資料已更新".to_string()); panel.set(String::new()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    let do_save_sn = move |_| {
        msg.set(String::new()); error.set(String::new());
        let pid = sn_pet_id.get();
        let grp = sn_group.get();
        spawn_local(async move {
            let body = json!({
                "diet": sn_diet.get(),
                "medication_name": sn_med_name.get(),
                "medication_dose": sn_med_dose.get(),
                "medication_freq": sn_med_freq.get(),
                "behavior": sn_behavior.get(),
                "group_housing": if grp == "true" { Some(true) } else if grp == "false" { Some(false) } else { None },
                "temp_preference": sn_temp.get(),
                "humidity_pref": sn_humidity.get(),
                "env_equipment": sn_env_notes.get(),
            });
            match api::post::<_, Value>(&format!("/pets/{}/special-needs", pid), &body).await {
                Ok(_) => { error.set(String::new()); msg.set("特殊需求已儲存".to_string()); panel.set(String::new()); load(); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <div class="flex justify-between items-center mb-2">
                <h1 class="page-title" style="margin-bottom:0">"寵物資料"</h1>
                <button class="btn btn-primary"
                    on:click=move |_| {
                        if panel.get() == "add" { panel.set(String::new()); }
                        else { panel.set("add".to_string()); error.set(String::new()); msg.set(String::new()); }
                    }>
                    {move || if panel.get() == "add" { "取消" } else { "+ 新增寵物" }}
                </button>
            </div>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            // 新增寵物表單
            {move || if panel.get() == "add" {
                view! {
                    <div class="card">
                        <div class="card-title">"新增寵物"</div>
                        <div class="grid-2">
                            <div class="form-group"><label>"寵物名稱 *"</label>
                                <input type="text" on:input=move |e| pet_name.set(event_target_value(&e)) /></div>
                            <div class="form-group"><label>"動物類型 *"</label>
                                <select on:change=move |e| pet_type.set(event_target_value(&e))>
                                    <option value="狗">"狗"</option>
                                    <option value="貓">"貓"</option>
                                    <option value="倉鼠">"倉鼠"</option>
                                    <option value="天竺鼠">"天竺鼠"</option>
                                    <option value="兔子">"兔子"</option>
                                </select>
                            </div>
                            <div class="form-group"><label>"品種"</label>
                                {move || {
                                    let cur_type = pet_type.get();
                                    let opts = breeds_for(&cur_type);
                                    let cur_breed = breed.get();
                                    // 選「其他」時 breed 設為空格作為 sentinel；用 is_empty（非 trim）才能讓輸入框出現
let is_other = !cur_breed.is_empty() && !opts.contains(&cur_breed.as_str());
                                    let select_val = if cur_breed.is_empty() { String::new() } else if is_other { "__other__".to_string() } else { cur_breed.clone() };
                                    view! {
                                        <select on:change=move |e| {
                                            let v = event_target_value(&e);
                                            if v == "__other__" { breed.set(" ".to_string()); }
                                            else { breed.set(v); }
                                        }>
                                            <option value="" selected=select_val.is_empty()>"-- 請選擇 --"</option>
                                            {opts.iter().map(|b| {
                                                let sel = &select_val == b;
                                                view! { <option value={*b} selected=sel>{*b}</option> }
                                            }).collect_view()}
                                            <option value="__other__" selected=is_other>"其他（手動輸入）"</option>
                                        </select>
                                        {if is_other {
                                            view! {
                                                <input type="text" placeholder="請輸入品種" style="margin-top:0.3rem"
                                                    prop:value=move || breed.get().trim_start().to_string()
                                                    on:input=move |e| breed.set(event_target_value(&e)) />
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                    }
                                }}
                            </div>
                            <div class="form-group"><label>"年齡（歲）"</label>
                                <input type="number" min="1" step="1" on:input=move |e| age.set(event_target_value(&e)) /></div>
                            <div class="form-group"><label>"疫苗資訊"</label>
                                <input type="text" on:input=move |e| vaccine_info.set(event_target_value(&e)) /></div>
                        </div>
                        // Photo upload
                        <div class="form-group">
                            <label>"寵物照片"<span style="font-size:0.78rem;color:var(--text-light);margin-left:0.3rem">"（選填，JPG / PNG）"</span></label>
                            <div class="photo-upload-row">
                                <label class="photo-upload-btn">
                                    <span class="ms">"photo_camera"</span>" 選擇照片"
                                    <input type="file" accept="image/jpeg,image/png" style="display:none"
                                        on:change=move |e| {
                                            use wasm_bindgen::JsCast;
                                            let input = e.target().unwrap()
                                                .dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                            if let Some(files) = input.files() {
                                                if let Some(file) = files.get(0) {
                                                    if let Ok(url) = web_sys::Url::create_object_url_with_blob(&file) {
                                                        add_photo_preview.set(url);
                                                    }
                                                    add_photo_file.set(Some(file));
                                                }
                                            }
                                        } />
                                </label>
                                {move || {
                                    let f = add_photo_file.get();
                                    if f.is_some() {
                                        view! { <span class="photo-filename">{f.unwrap().name()}</span> }.into_any()
                                    } else {
                                        view! { <span class="photo-filename" style="color:var(--text-light)">"未選擇"</span> }.into_any()
                                    }
                                }}
                            </div>
                            {move || {
                                let preview = add_photo_preview.get();
                                if !preview.is_empty() {
                                    view! {
                                        <img src=preview
                                            style="margin-top:0.4rem;height:80px;border-radius:8px;object-fit:cover;border:1.5px solid var(--latte)"
                                            alt="預覽" />
                                    }.into_any()
                                } else { view! { <span></span> }.into_any() }
                            }}
                        </div>
                        <button class="btn btn-success" on:click=do_add>"新增"</button>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}

            // 修改寵物表單
            {move || {
                let p = panel.get();
                if p.starts_with("edit:") {
                    view! {
                        <div class="card">
                            <div class="card-title">"修改寵物資料"</div>
                            <div class="grid-2">
                                <div class="form-group"><label>"寵物名稱 *"</label>
                                    <input type="text"
                                        prop:value=move || edit_name.get()
                                        on:input=move |e| edit_name.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"品種"</label>
                                    {move || {
                                        let cur_type = edit_pet_type.get();
                                        let opts = breeds_for(&cur_type);
                                        let cur_breed = edit_breed.get();
                                        // 選「其他」時 breed 設為空格作為 sentinel；用 is_empty（非 trim）才能讓輸入框出現
let is_other = !cur_breed.is_empty() && !opts.contains(&cur_breed.as_str());
                                        let select_val = if cur_breed.is_empty() { String::new() } else if is_other { "__other__".to_string() } else { cur_breed.clone() };
                                        view! {
                                            <select on:change=move |e| {
                                                let v = event_target_value(&e);
                                                if v == "__other__" { edit_breed.set(" ".to_string()); }
                                                else { edit_breed.set(v); }
                                            }>
                                                <option value="" selected=select_val.is_empty()>"-- 請選擇 --"</option>
                                                {opts.iter().map(|b| {
                                                    let sel = &select_val == b;
                                                    view! { <option value={*b} selected=sel>{*b}</option> }
                                                }).collect_view()}
                                                <option value="__other__" selected=is_other>"其他（手動輸入）"</option>
                                            </select>
                                            {if is_other {
                                                view! {
                                                    <input type="text" placeholder="請輸入品種" style="margin-top:0.3rem"
                                                        prop:value=move || edit_breed.get().trim_start().to_string()
                                                        on:input=move |e| edit_breed.set(event_target_value(&e)) />
                                                }.into_any()
                                            } else { view! { <span></span> }.into_any() }}
                                        }
                                    }}
                                </div>
                                <div class="form-group"><label>"年齡（歲）"</label>
                                    <input type="number" min="1" step="1"
                                        prop:value=move || edit_age.get()
                                        on:input=move |e| edit_age.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"疫苗資訊"</label>
                                    <input type="text"
                                        prop:value=move || edit_vaccine.get()
                                        on:input=move |e| edit_vaccine.set(event_target_value(&e)) /></div>
                            </div>
                            <div class="flex gap-2">
                                <button class="btn btn-success" on:click=do_edit>"儲存修改"</button>
                                <button class="btn" on:click=move |_| panel.set(String::new())>"取消"</button>
                            </div>
                        </div>
                    }.into_any()
                } else { view! { <span></span> }.into_any() }
            }}

            // 特殊需求表單
            {move || {
                let p = panel.get();
                if p.starts_with("sn:") {
                    view! {
                        <div class="card">
                            <div class="card-title">"特殊需求設定"</div>
                            <div class="grid-2">
                                <div class="form-group"><label>"飲食限制"</label>
                                    <input type="text" placeholder="如：不吃雞肉"
                                        prop:value=move || sn_diet.get()
                                        on:input=move |e| sn_diet.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"用藥名稱"</label>
                                    <input type="text"
                                        prop:value=move || sn_med_name.get()
                                        on:input=move |e| sn_med_name.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"用藥劑量"</label>
                                    <input type="text"
                                        prop:value=move || sn_med_dose.get()
                                        on:input=move |e| sn_med_dose.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"用藥頻率"</label>
                                    <input type="text" placeholder="如：每日兩次"
                                        prop:value=move || sn_med_freq.get()
                                        on:input=move |e| sn_med_freq.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"行為特性"</label>
                                    <input type="text" placeholder="如：怕陌生人"
                                        prop:value=move || sn_behavior.get()
                                        on:input=move |e| sn_behavior.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"可群養"</label>
                                    <select on:change=move |e| sn_group.set(event_target_value(&e))>
                                        <option value="" selected=move || sn_group.get().is_empty()>"未設定"</option>
                                        <option value="true" selected=move || sn_group.get() == "true">"可"</option>
                                        <option value="false" selected=move || sn_group.get() == "false">"不可"</option>
                                    </select>
                                </div>
                                <div class="form-group"><label>"溫度偏好"</label>
                                    <input type="text" placeholder="如：20-25°C"
                                        prop:value=move || sn_temp.get()
                                        on:input=move |e| sn_temp.set(event_target_value(&e)) /></div>
                                <div class="form-group"><label>"濕度偏好"</label>
                                    <input type="text" placeholder="如：50-60%"
                                        prop:value=move || sn_humidity.get()
                                        on:input=move |e| sn_humidity.set(event_target_value(&e)) /></div>
                            </div>
                            <div class="form-group"><label>"環境需求備註"</label>
                                <textarea rows="2" placeholder="如：需要躲藏空間"
                                    prop:value=move || sn_env_notes.get()
                                    on:input=move |e| sn_env_notes.set(event_target_value(&e))></textarea></div>
                            <div class="flex gap-2">
                                <button class="btn btn-success" on:click=do_save_sn>"儲存特殊需求"</button>
                                <button class="btn" on:click=move |_| panel.set(String::new())>"取消"</button>
                            </div>
                        </div>
                    }.into_any()
                } else { view! { <span></span> }.into_any() }
            }}

            <div class="table-container">
                <table>
                    <thead>
                        <tr>
                            <th>"名稱"</th><th>"類型"</th><th>"品種"</th><th>"年齡"</th>
                            <th>"特殊需求"</th><th>"操作"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || pets.get().iter().map(|p| {
                            let p = p.clone();
                            let name = p["name"].as_str().unwrap_or("").to_string();
                            let ptype = p["petType"].as_str().unwrap_or("").to_string();
                            let breed_v = p["breed"].as_str().unwrap_or("").to_string();
                            let breed_display = if breed_v.is_empty() { "-".to_string() } else { breed_v.clone() };
                            let photo = media_url(p["photoUrl"].as_str().unwrap_or(""));
                            let icon_src = if photo.is_empty() { breed_image(&ptype, &breed_v).to_string() } else { photo };
                            let age_v = p["age"].as_i64().map(|a| format!("{}歲", a)).unwrap_or("-".to_string());
                            let has_special = p["hasSpecialNeeds"].as_bool().unwrap_or(false);
                            let p2 = p.clone();
                            view! {
                                <tr>
                                    <td>
                                        <div style="display:flex;align-items:center;gap:0.5rem">
                                            <img src=icon_src style="width:36px;height:36px;border-radius:50%;object-fit:cover" />
                                            <span>{name}</span>
                                        </div>
                                    </td>
                                    <td>{ptype}</td>
                                    <td>{breed_display}</td>
                                    <td>{age_v}</td>
                                    <td>{if has_special { view! { <span class="badge badge-red">"有"</span> }.into_any() } else { view! { <span class="text-muted">"-"</span> }.into_any() }}</td>
                                    <td>
                                        <div class="flex gap-1">
                                            <button class="btn btn-primary btn-sm"
                                                on:click=move |_| open_edit(&p)>"修改"</button>
                                            <button class="btn btn-sm" style="background:#ed8936;color:white"
                                                on:click=move |_| open_sn(&p2)>"特殊需求"</button>
                                        </div>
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

fn fmt_consultation_ts(ms: i64) -> String {
    if ms <= 0 { return String::new(); }
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    format!("{:04}-{:02}-{:02} {:02}:{:02}",
        d.get_full_year(), d.get_month()+1, d.get_date(),
        d.get_hours(), d.get_minutes())
}

#[component]
fn MyConsultations(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let _ = user;
    let consultations: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let content = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            if let Ok(v) = api::get::<Value>("/consultations").await {
                consultations.set(v.as_array().cloned().unwrap_or_default());
            }
        });
    };
    load();

    let do_submit = move |_| {
        let c = content.get();
        if c.trim().is_empty() { error.set("請填寫諮詢內容".to_string()); return; }
        error.set(String::new());
        spawn_local(async move {
            let body = json!({ "content": c });
            match api::post::<_, Value>("/consultations", &body).await {
                Ok(_) => {
                    msg.set("諮詢已提交，櫃檯回覆後會出現在下方紀錄".to_string());
                    content.set(String::new());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"諮詢紀錄"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div class="card-title">"提交新諮詢"</div>
                <div class="form-group"><label>"諮詢內容"</label>
                    <textarea rows="4" placeholder="請輸入想諮詢的內容"
                        prop:value=move || content.get()
                        on:input=move |e| content.set(event_target_value(&e))></textarea></div>
                <button class="btn btn-primary" on:click=do_submit>"提交諮詢"</button>
            </div>

            {move || consultations.get().iter().map(|c| {
                let content_v = c["content"].as_str().unwrap_or("").to_string();
                let status = c["status"].as_str().unwrap_or("").to_string();
                let status2 = status.clone();
                let reply = c["repliedContent"].as_str().unwrap_or("").to_string();
                let created_at = c["createdAt"].as_i64().unwrap_or(0);
                let replied_at = c["repliedAt"].as_i64().unwrap_or(0);
                let created_label = fmt_consultation_ts(created_at);
                let replied_label = fmt_consultation_ts(replied_at);
                view! {
                    <div class="card">
                        <div class="flex justify-between items-center">
                            <div class="text-muted" style="font-size:0.85rem">{created_label}</div>
                            <span class=if status == "已回覆" { "badge badge-green" } else { "badge badge-yellow" }>{status2}</span>
                        </div>
                        <div style="margin-top:0.4rem;white-space:pre-wrap">{content_v}</div>
                        {if !reply.is_empty() {
                            view! {
                                <div style="background:#f0f4f8;padding:0.75rem;border-radius:8px;margin-top:0.75rem">
                                    <div style="font-size:0.8rem;color:#718096;margin-bottom:0.25rem">
                                        "櫃檯回覆 " {replied_label}
                                    </div>
                                    <div style="white-space:pre-wrap">{reply}</div>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="text-muted" style="margin-top:0.5rem;font-size:0.85rem">"櫃檯尚未回覆，請耐心等候"</div>
                            }.into_any()
                        }}
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn MyReviews(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    // Appointments that are 已完成 and don't yet have a review
    let reviewable: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let reviews: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_appt_id = RwSignal::new(0i64);
    let rating = RwSignal::new("5".to_string());
    let comment = RwSignal::new(String::new());
    let review_photo_file: RwSignal<Option<web_sys::File>> = RwSignal::new(None);
    let review_photo_preview = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            let mut reviewed_ids: std::collections::HashSet<i64> = std::collections::HashSet::new();
            if let Ok(v) = api::get::<Value>("/reviews").await {
                let list = v.as_array().cloned().unwrap_or_default();
                for r in &list {
                    if let Some(id) = r["appointmentId"].as_i64() {
                        reviewed_ids.insert(id);
                    }
                }
                reviews.set(list);
            }
            if let Ok(v) = api::get::<Value>("/appointments").await {
                let eligible: Vec<Value> = v.as_array().cloned().unwrap_or_default()
                    .into_iter()
                    .filter(|a| {
                        a["status"].as_str() == Some("已完成") &&
                        !reviewed_ids.contains(&a["id"].as_i64().unwrap_or(-1))
                    })
                    .collect();
                reviewable.set(eligible);
            }
        });
    };
    load();

    let do_submit = move |_| {
        let appt_id = selected_appt_id.get();
        if appt_id == 0 { error.set("請選擇預約".to_string()); return; }
        let r = rating.get().parse::<i32>().unwrap_or(5);
        spawn_local(async move {
            let body = json!({ "appointment_id": appt_id, "rating": r, "comment": comment.get() });
            match api::post::<_, Value>("/reviews", &body).await {
                Ok(resp_val) => {
                    let review_id = resp_val["reviewId"].as_i64().unwrap_or(0);
                    if review_id > 0 {
                        if let Some(f) = review_photo_file.get() {
                            let _ = api::upload_photo(&format!("/reviews/{}/photos", review_id), f).await;
                        }
                    }
                    review_photo_file.set(None);
                    review_photo_preview.set(String::new());
                    msg.set("評價已提交".to_string());
                    load();
                }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"我的評價"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div class="card-title">"提交評價"</div>
                {move || if reviewable.get().is_empty() {
                    view! { <div class="text-muted">"目前無可評價的預約"</div> }.into_any()
                } else {
                    view! {
                        <div>
                            <div class="form-group"><label>"選擇已完成的預約"</label>
                                <select on:change=move |e| {
                                    selected_appt_id.set(event_target_value(&e).parse::<i64>().unwrap_or(0));
                                }>
                                    <option value="0">"-- 選擇預約 --"</option>
                                    {move || reviewable.get().iter().map(|a| {
                                        let id = a["id"].as_i64().unwrap_or(0);
                                        let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                        let pet = a["petName"].as_str().unwrap_or("").to_string();
                                        view! { <option value=id.to_string()>{format!("{} - {}", no, pet)}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                            <div class="form-group"><label>"評分 (1-5分)"</label>
                                <select on:change=move |e| rating.set(event_target_value(&e))>
                                    <option value="5">"5 - 非常滿意"</option>
                                    <option value="4">"4 - 滿意"</option>
                                    <option value="3">"3 - 普通"</option>
                                    <option value="2">"2 - 不滿意"</option>
                                    <option value="1">"1 - 非常不滿意"</option>
                                </select>
                            </div>
                            <div class="form-group"><label>"評論"</label>
                                <textarea rows="3" on:input=move |e| comment.set(event_target_value(&e))></textarea></div>
                            <div class="form-group">
                                <label>"附上照片"<span class="optional-tag">"選填"</span></label>
                                <div class="photo-upload-row">
                                    <label class="photo-upload-btn">
                                        <span class="ms">"photo_camera"</span>" 選擇照片"
                                        <input type="file" accept="image/jpeg,image/png" style="display:none"
                                            on:change=move |e| {
                                                use wasm_bindgen::JsCast;
                                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                if let Some(files) = input.files() {
                                                    if let Some(file) = files.get(0) {
                                                        let url = web_sys::Url::create_object_url_with_blob(&file).unwrap_or_default();
                                                        review_photo_preview.set(url);
                                                        review_photo_file.set(Some(file));
                                                    }
                                                }
                                            } />
                                    </label>
                                    {move || {
                                        let name = review_photo_file.get().map(|f| f.name()).unwrap_or_default();
                                        if name.is_empty() { view! { <span class="photo-filename text-muted">"未選擇"</span> }.into_any() }
                                        else { view! { <span class="photo-filename">{name}</span> }.into_any() }
                                    }}
                                </div>
                                {move || if !review_photo_preview.get().is_empty() {
                                    view! { <img src=review_photo_preview.get() style="max-width:160px;max-height:120px;margin-top:0.4rem;border-radius:6px" /> }.into_any()
                                } else { view! { <span></span> }.into_any() }}
                            </div>
                            <button class="btn btn-primary" on:click=do_submit>"提交評價"</button>
                        </div>
                    }.into_any()
                }}
            </div>

            <h2 class="section-title">"過去評價"</h2>
            {move || reviews.get().iter().map(|r| {
                let appt_id = r["appointmentId"].as_i64().unwrap_or(0);
                let rating_v = r["rating"].as_i64().unwrap_or(0);
                let comment_v = r["content"].as_str().unwrap_or("").to_string();
                let stars = "★".repeat(rating_v as usize) + &"☆".repeat((5 - rating_v) as usize);
                view! {
                    <div class="card">
                        <div class="flex justify-between">
                            <span>{format!("預約 #{}", appt_id)}</span>
                            <span class="badge badge-blue">{stars}</span>
                        </div>
                        {if !comment_v.is_empty() { view! { <div class="mt-1">{comment_v}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

/// Feature: 查看預約
/// Rule: 會員可查看自己的歷史預約紀錄
#[component]
fn MyHistory() -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());

    spawn_local(async move {
        match api::get::<Value>("/appointments?type=history").await {
            Ok(v) => appointments.set(v.as_array().cloned().unwrap_or_default()),
            Err(e) => error.set(e),
        }
    });

    view! {
        <div>
            <h1 class="page-title">"歷史預約紀錄"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || {
                let appts = appointments.get();
                // Filter to completed/cancelled
                let history: Vec<_> = appts.iter()
                    .filter(|a| {
                        let st = a["status"].as_str().unwrap_or("");
                        st == "已完成" || st == "已取消"
                    })
                    .cloned().collect();
                if history.is_empty() {
                    view! { <div class="text-muted">"目前無歷史預約紀錄"</div> }.into_any()
                } else {
                    view! {
                        <div class="table-container">
                            <table>
                                <thead><tr>
                                    <th>"預約編號"</th><th>"寵物"</th><th>"類型"</th>
                                    <th>"預約時間"</th><th>"預估費用"</th><th>"狀態"</th><th>"付款狀態"</th>
                                </tr></thead>
                                <tbody>
                                    {history.iter().map(|a| {
                                        let appt_no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                        let pet_name = a["petName"].as_str().unwrap_or("").to_string();
                                        let btype = a["bookingType"].as_str().unwrap_or("").to_string();
                                        // 時間欄位在後端是 BIGINT(毫秒)，序列化為數字，須用 as_i64 讀取
                                        let service_at = a["serviceAt"].as_i64().unwrap_or(0);
                                        let check_in_at = a["checkInAt"].as_i64().unwrap_or(0);
                                        let check_out_at = a["checkOutAt"].as_i64().unwrap_or(0);
                                        let time_display = if service_at > 0 {
                                            fmt_consultation_ts(service_at)
                                        } else if check_in_at > 0 {
                                            let ci = fmt_consultation_ts(check_in_at);
                                            if check_out_at > 0 {
                                                format!("{} ~ {}", ci, fmt_consultation_ts(check_out_at))
                                            } else { ci }
                                        } else {
                                            "—".to_string()
                                        };
                                        let status = a["status"].as_str().unwrap_or("").to_string();
                                        let payment_status = a["paymentStatus"].as_str().unwrap_or("").to_string();
                                        let estimated_fee = a["estimatedFee"].as_i64();
                                        let status_cls = status_badge_class(&status);
                                        view! {
                                            <tr>
                                                <td>{appt_no}</td>
                                                <td>{pet_name}</td>
                                                <td>{booking_type_label(&btype)}</td>
                                                <td>{time_display}</td>
                                                <td>{estimated_fee.map(|f| format!("${}", f)).unwrap_or_default()}</td>
                                                <td><span class=status_cls>{status_display_label(&status).to_string()}</span></td>
                                                <td>{payment_status}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}

#[component]
fn ServiceList() -> impl IntoView {
    let services: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let error = RwSignal::new(String::new());

    spawn_local(async move {
        match api::get::<Value>("/services").await {
            Ok(v) => {
                let svcs = v["services"].as_array()
                    .or_else(|| v.as_array())
                    .cloned().unwrap_or_default();
                services.set(svcs);
            }
            Err(e) => error.set(e),
        }
    });

    view! {
        <div>
            <h1 class="page-title">"服務項目"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            <div class="table-container">
                <table>
                    <thead><tr>
                        <th>"名稱"</th><th>"類型"</th><th>"適用寵物"</th><th>"時長(分)"</th><th>"價格"</th>
                    </tr></thead>
                    <tbody>
                        {move || services.get().iter()
                            .filter(|s| s["isActive"].as_bool().unwrap_or(true))
                            .map(|s| {
                                let name = s["name"].as_str().unwrap_or("").to_string();
                                let stype = s["serviceType"].as_str().unwrap_or("").to_string();
                                let duration = s["durationMin"].as_i64().unwrap_or(0);
                                let price = s["price"].as_i64().unwrap_or(0);
                                let pet_types = s["petTypes"].as_array()
                                    .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join("、"))
                                    .unwrap_or_default();
                                view! {
                                    <tr>
                                        <td>{name}</td>
                                        <td>{stype}</td>
                                        <td>{pet_types}</td>
                                        <td>{duration.to_string()}</td>
                                        <td>{format!("${}", price)}</td>
                                    </tr>
                                }
                            }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

pub fn status_badge_class(status: &str) -> &'static str {
    match status {
        "待服務" => "badge badge-blue",
        "待客戶確認" => "badge badge-alert",
        "進行中" => "badge badge-yellow",
        "服務完成_待交付" => "badge badge-orange",
        "已完成" => "badge badge-green",
        "已取消" => "badge badge-gray",
        _ => "badge badge-gray",
    }
}

/// 會員介面顯示用的狀態文字（後端原值 → 縮寫）。
/// `"待客戶確認"` 在會員自己的列表中縮寫成 `"待確認"`，更直接。
pub fn status_display_label(status: &str) -> &str {
    match status {
        "待客戶確認" => "待確認",
        s => s,
    }
}

pub fn booking_type_label(t: &str) -> &'static str {
    match t {
        "美容" | "美容預約" => "美容",
        "旅宿" | "旅宿預約" => "旅宿",
        "旅宿+美容" | "美容+旅宿" | "旅宿+美容預約" => "旅宿+美容",
        _ => "其他",
    }
}
