use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};
use gloo_storage::{SessionStorage, Storage};
use crate::{CurrentUser, api, media_url};
use crate::pages::pet_visual::breed_image;

#[component]
pub fn GroomerPages(
    page: String,
    user: RwSignal<Option<CurrentUser>>,
    active_page: RwSignal<String>,
) -> impl IntoView {
    match page.as_str() {
        "gr_schedule" => view! { <GroomerSchedule user=user active_page=active_page /> }.into_any(),
        "gr_service_records" => view! { <GroomerServiceRecords user=user /> }.into_any(),
        "gr_pets" => view! { <GroomerPets user=user /> }.into_any(),
        "gr_incidents" => view! { <GroomerIncidents user=user /> }.into_any(),
        _ => view! { <GroomerHome user=user active_page=active_page /> }.into_any(),
    }
}

#[component]
fn GroomerHome(user: RwSignal<Option<CurrentUser>>, active_page: RwSignal<String>) -> impl IntoView {
    let name = move || user.get().map(|u| u.name.clone()).unwrap_or_default();
    view! {
        <div>
            <h1 class="page-title">{move || format!("美容師工作台 - {}", name())}</h1>
            <div class="stats-grid">
                <div class="stat-card" style="cursor:pointer" on:click=move |_| active_page.set("gr_schedule".to_string())>
                    <div class="stat-number"><span class="ms">"calendar_month"</span></div>
                    <div class="stat-label">"我的排程"</div>
                </div>
                <div class="stat-card" style="cursor:pointer" on:click=move |_| active_page.set("gr_service_records".to_string())>
                    <div class="stat-number"><span class="ms">"edit_note"</span></div>
                    <div class="stat-label">"服務紀錄"</div>
                </div>
                <div class="stat-card" style="cursor:pointer" on:click=move |_| active_page.set("gr_incidents".to_string())>
                    <div class="stat-number"><span class="ms">"warning"</span></div>
                    <div class="stat-label">"提交異常"</div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn GroomerSchedule(user: RwSignal<Option<CurrentUser>>, active_page: RwSignal<String>) -> impl IntoView {
    let schedule: RwSignal<Option<Value>> = RwSignal::new(None);
    let error = RwSignal::new(String::new());

    spawn_local(async move {
        match api::get::<Value>("/groomers/schedule").await {
            Ok(v) => schedule.set(Some(v)),
            Err(e) => error.set(e),
        }
    });

    let weekday_label = |w: i64| match w {
        0 => "週日", 1 => "週一", 2 => "週二", 3 => "週三", 4 => "週四", 5 => "週五", 6 => "週六",
        _ => "未知",
    };

    view! {
        <div>
            <h1 class="page-title">"我的工作排程"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            {move || if let Some(sched) = schedule.get() {
                let slots = sched["slots"].as_array().cloned().unwrap_or_default();
                let appointments = sched["appointments"].as_array().cloned().unwrap_or_default();
                view! {
                    <div class="grid-2">
                        <div class="card">
                            <div class="card-title">"可用時段"</div>
                            {slots.iter().map(|s| {
                                let wd = s["weekday"].as_i64().unwrap_or(0);
                                let start = s["slotStart"].as_str().unwrap_or("").to_string();
                                let end = s["slotEnd"].as_str().unwrap_or("").to_string();
                                view! {
                                    <div class="flex justify-between" style="padding:0.4rem 0;border-bottom:1px solid #e2e8f0">
                                        <span>{weekday_label(wd)}</span>
                                        <span>{format!("{} - {}", start, end)}</span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                        <div class="card">
                            <div class="card-title">"待服務預約"</div>
                            <div class="text-muted" style="font-size:0.8rem;margin-bottom:0.5rem">"點擊任一筆預約即可前往填寫服務紀錄"</div>
                            {appointments.iter().map(|a| {
                                let appt_id = a["appointmentId"].as_i64().unwrap_or_else(|| a["id"].as_i64().unwrap_or(0));
                                let appt_no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                let pet = a["petName"].as_str().unwrap_or("").to_string();
                                let pet_type = a["petType"].as_str().unwrap_or("").to_string();
                                let member = a["memberName"].as_str().unwrap_or("").to_string();
                                let service = a["serviceName"].as_str().unwrap_or("").to_string();
                                let service_at = a["serviceAt"].as_str().unwrap_or("").to_string();
                                let check_in = a["checkInAt"].as_str().unwrap_or("").to_string();
                                let time = if service_at.is_empty() { check_in } else { service_at };
                                view! {
                                    <div class="card" style="margin-bottom:0.5rem;padding:0.75rem;cursor:pointer"
                                        on:click=move |_| {
                                            let _ = SessionStorage::set("gr_focus_appt_id", appt_id);
                                            active_page.set("gr_service_records".to_string());
                                        }>
                                        <div class="flex justify-between">
                                            <span style="font-weight:600">{format!("{} ({})", pet, pet_type)}</span>
                                            <span class="text-muted">{time}</span>
                                        </div>
                                        <div class="text-muted">{format!("{} - {}", member, service)}</div>
                                        <div class="text-muted" style="font-size:0.8rem">{appt_no}</div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }.into_any()
            } else {
                view! { <div class="loading">"載入中..."</div> }.into_any()
            }}
        </div>
    }
}

#[component]
fn GroomerServiceRecords(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_appt = RwSignal::new(0i64);
    let selected_appt_no = RwSignal::new(String::new());
    let selected_booking_type = RwSignal::new(String::new());
    let pet_info: RwSignal<Option<Value>> = RwSignal::new(None);
    let service_items: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let record_notes = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    // 美容服務項目勾選 — 須在 select_appt 閉包之前宣告
    let service_items_checked: RwSignal<Vec<i64>> = RwSignal::new(vec![]);

    // 特殊需求達成狀態 signals — 須在 select_appt 閉包之前宣告
    let sn_diet_status = RwSignal::new("未確認".to_string());
    let sn_diet_notes = RwSignal::new(String::new());
    let sn_med_status = RwSignal::new("未確認".to_string());
    let sn_med_notes = RwSignal::new(String::new());
    let sn_behavior_status = RwSignal::new("未確認".to_string());
    let sn_behavior_notes = RwSignal::new(String::new());
    let sn_env_status = RwSignal::new("未確認".to_string());
    let sn_env_notes = RwSignal::new(String::new());
    let sn_group_status = RwSignal::new("未確認".to_string());
    let sn_group_notes = RwSignal::new(String::new());

    // 飲食活動環境 fields
    let diet_note = RwSignal::new(String::new());
    let activity = RwSignal::new(String::new());
    let environment = RwSignal::new(String::new());
    // 健康觀察 fields
    let health = RwSignal::new(String::new());
    // 美容前後照 fields
    let before_photo_file: RwSignal<Option<web_sys::File>> = RwSignal::new(None);
    let after_photo_file: RwSignal<Option<web_sys::File>> = RwSignal::new(None);
    let before_photo_preview = RwSignal::new(String::new());
    let after_photo_preview = RwSignal::new(String::new());

    // 提交狀態 + 必填缺漏清單
    let submitting = RwSignal::new(false);
    let missing_fields: RwSignal<Vec<String>> = RwSignal::new(vec![]);

    let select_appt = move |appt_id: i64, appt_no: String, pet_id: i64| {
        selected_appt.set(appt_id);
        selected_appt_no.set(appt_no.clone());
        // 還原這筆預約的草稿（若 SessionStorage 有）；沒有就清空表單
        let key = format!("gr_record_draft_{}", appt_id);
        if let Ok(draft) = SessionStorage::get::<Value>(&key) {
            diet_note.set(draft["diet_note"].as_str().unwrap_or("").to_string());
            activity.set(draft["activity"].as_str().unwrap_or("").to_string());
            environment.set(draft["environment"].as_str().unwrap_or("").to_string());
            health.set(draft["health"].as_str().unwrap_or("").to_string());
            record_notes.set(draft["notes"].as_str().unwrap_or("").to_string());
            let checked: Vec<i64> = draft["service_items_checked"].as_array()
                .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
                .unwrap_or_default();
            service_items_checked.set(checked);
        } else {
            diet_note.set(String::new());
            activity.set(String::new());
            environment.set(String::new());
            health.set(String::new());
            record_notes.set(String::new());
            service_items_checked.set(vec![]);
        }
        // 圖片檔無法序列化，每次切換預約清空
        before_photo_file.set(None);
        after_photo_file.set(None);
        before_photo_preview.set(String::new());
        after_photo_preview.set(String::new());
        missing_fields.set(vec![]);
        // Reset special needs signals
        sn_diet_status.set("未確認".to_string()); sn_diet_notes.set(String::new());
        sn_med_status.set("未確認".to_string()); sn_med_notes.set(String::new());
        sn_behavior_status.set("未確認".to_string()); sn_behavior_notes.set(String::new());
        sn_env_status.set("未確認".to_string()); sn_env_notes.set(String::new());
        sn_group_status.set("未確認".to_string()); sn_group_notes.set(String::new());
        spawn_local(async move {
            if pet_id > 0 {
                if let Ok(pet) = api::get::<Value>(&format!("/pets/{}", pet_id)).await {
                    pet_info.set(Some(pet));
                }
            }
            if let Ok(v) = api::get::<Value>(&format!("/appointments/{}", appt_id)).await {
                let items = v["serviceItems"].as_array().cloned().unwrap_or_default();
                service_items.set(items);
                let bt = v["bookingType"].as_str().unwrap_or("").to_string();
                selected_booking_type.set(bt);
            }
            // Load existing special needs statuses
            if let Ok(v) = api::get::<Value>(&format!("/service-records/special-needs-status?appointment_id={}", appt_id)).await {
                if let Some(arr) = v.as_array() {
                    for item in arr {
                        let cat = item["needsCategory"].as_str().unwrap_or("");
                        let st = item["status"].as_str().unwrap_or("未確認").to_string();
                        let nt = item["notes"].as_str().unwrap_or("").to_string();
                        match cat {
                            "飲食" => { sn_diet_status.set(st); sn_diet_notes.set(nt); }
                            "用藥" => { sn_med_status.set(st); sn_med_notes.set(nt); }
                            "行為" => { sn_behavior_status.set(st); sn_behavior_notes.set(nt); }
                            "環境" => { sn_env_status.set(st); sn_env_notes.set(nt); }
                            "群養" => { sn_group_status.set(st); sn_group_notes.set(nt); }
                            _ => {}
                        }
                    }
                }
            }
        });
    };

    // 從「我的排程」過來時，會帶 gr_focus_appt_id；載入清單後自動 select 那一筆
    let focus_appt_id = SessionStorage::get::<i64>("gr_focus_appt_id").unwrap_or(0);
    if focus_appt_id > 0 {
        let _ = SessionStorage::delete("gr_focus_appt_id");
    }

    // Load groomer's upcoming appointments
    spawn_local(async move {
        if let Ok(v) = api::get::<Value>("/groomers/schedule").await {
            let appts = v["appointments"].as_array().cloned().unwrap_or_default();
            // 找出帶過來的那筆，自動選取
            if focus_appt_id > 0 {
                if let Some(a) = appts.iter().find(|a| {
                    a["appointmentId"].as_i64().unwrap_or_else(|| a["id"].as_i64().unwrap_or(0)) == focus_appt_id
                }) {
                    let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                    let pet_id = a["petId"].as_i64().unwrap_or(0);
                    select_appt(focus_appt_id, no, pet_id);
                }
            }
            appointments.set(appts);
        }
    });

    // 自動儲存草稿：依目前選中的 appt_id 把表單欄位寫進 SessionStorage。
    // 切到別頁再回來，select_appt 會從 SessionStorage 讀回。檔案物件無法序列化，需重新選擇。
    Effect::new(move |_| {
        let appt_id = selected_appt.get();
        if appt_id == 0 { return; }
        let draft = serde_json::json!({
            "diet_note": diet_note.get(),
            "activity": activity.get(),
            "environment": environment.get(),
            "health": health.get(),
            "service_items_checked": service_items_checked.get(),
            "notes": record_notes.get(),
        });
        let _ = SessionStorage::set(&format!("gr_record_draft_{}", appt_id), draft);
    });

    let do_update_item = move |item_id: i64, new_status: String| {
        spawn_local(async move {
            let body = json!({ "item_status": new_status });
            match api::put::<_, Value>(&format!("/service-items/{}", item_id), &body).await {
                Ok(_) => msg.set("服務項目狀態已更新".to_string()),
                Err(e) => error.set(e),
            }
        });
    };
    let submit_sn_status = move |category: &'static str, status_sig: RwSignal<String>, notes_sig: RwSignal<String>| {
        let appt_id = selected_appt.get();
        if appt_id == 0 { return; }
        let st = status_sig.get();
        let nt = notes_sig.get();
        spawn_local(async move {
            let body = json!({
                "appointment_id": appt_id,
                "needs_category": category,
                "status": st,
                "notes": nt
            });
            match api::post::<_, Value>("/service-records/special-needs-status", &body).await {
                Ok(_) => msg.set(format!("「{}」需求狀態已儲存", category)),
                Err(e) => error.set(e),
            }
        });
    };

    // ── 統一提交 ──────────────────────────────────────────────
    // 一次驗證所有必填欄位，列出缺漏；通過後依序送出所有需要的 service_records
    let do_submit_all = move |_| {
        let appt_id = selected_appt.get();
        if appt_id == 0 { error.set("請選擇預約".to_string()); return; }
        let bt = selected_booking_type.get();
        let need_lodging = bt.contains("旅宿");
        let need_grooming = bt.contains("美容");

        let d = diet_note.get();
        let a = activity.get();
        let e_ = environment.get();
        let h = health.get();
        let items_list = service_items.get();
        let checked_ids = service_items_checked.get();
        let groom_item_names: Vec<String> = items_list.iter()
            .filter(|it| it["serviceType"].as_str() == Some("美容"))
            .filter(|it| checked_ids.contains(&it["id"].as_i64().unwrap_or(-1)))
            .map(|it| it["serviceName"].as_str().unwrap_or("").to_string())
            .collect();
        let has_groom_items_in_appt = items_list.iter()
            .any(|it| it["serviceType"].as_str() == Some("美容"));
        let bf = before_photo_file.get();
        let af = after_photo_file.get();
        let note = record_notes.get();

        // 蒐集缺漏項目
        let mut missing: Vec<String> = vec![];
        if need_lodging {
            if d.trim().is_empty() { missing.push("飲食活動環境 → 飲食狀況".to_string()); }
            if a.trim().is_empty() { missing.push("飲食活動環境 → 活動狀況".to_string()); }
            if e_.trim().is_empty() { missing.push("飲食活動環境 → 環境狀況".to_string()); }
            if h.trim().is_empty() { missing.push("健康觀察 → 健康狀況".to_string()); }
        }
        if need_grooming && has_groom_items_in_appt {
            if groom_item_names.is_empty() { missing.push("美容服務項目 → 請至少勾選一項已完成的服務".to_string()); }
            if bf.is_none() { missing.push("美容前後對比照 → 美容前照片".to_string()); }
            if af.is_none() { missing.push("美容前後對比照 → 美容後照片".to_string()); }
        }
        if !missing.is_empty() {
            missing_fields.set(missing);
            error.set(String::new());
            return;
        }
        missing_fields.set(vec![]);
        submitting.set(true);

        spawn_local(async move {
            // 依需要逐筆 POST
            let mut errors: Vec<String> = vec![];

            if need_lodging {
                let body = json!({
                    "appointment_id": appt_id,
                    "record_type": "飲食活動環境",
                    "diet_note": d, "activity": a, "environment": e_,
                });
                if let Err(e) = api::post::<_, Value>("/service-records", &body).await {
                    errors.push(format!("飲食活動環境：{}", e));
                }
                let body = json!({
                    "appointment_id": appt_id,
                    "record_type": "健康觀察",
                    "health": h,
                });
                if let Err(e) = api::post::<_, Value>("/service-records", &body).await {
                    errors.push(format!("健康觀察：{}", e));
                }
            }

            if need_grooming && has_groom_items_in_appt {
                let body = json!({
                    "appointment_id": appt_id,
                    "record_type": "美容服務項目",
                    "service_items": groom_item_names.join("、"),
                });
                if let Err(e) = api::post::<_, Value>("/service-records", &body).await {
                    errors.push(format!("美容服務項目：{}", e));
                }
                let body = json!({
                    "appointment_id": appt_id,
                    "record_type": "美容前後照",
                });
                match api::post::<_, Value>("/service-records", &body).await {
                    Ok(resp_val) => {
                        let record_id = resp_val["recordId"].as_i64().unwrap_or(0);
                        if record_id > 0 {
                            if let Some(f) = bf {
                                let _ = api::upload_photo(
                                    &format!("/service-records/{}/photos?type=before", record_id), f).await;
                            }
                            if let Some(f) = af {
                                let _ = api::upload_photo(
                                    &format!("/service-records/{}/photos?type=after", record_id), f).await;
                            }
                        }
                    }
                    Err(e) => errors.push(format!("美容前後照：{}", e)),
                }
            }

            // 一般備註：選填，有內容才送
            if !note.trim().is_empty() {
                let body = json!({
                    "appointment_id": appt_id,
                    "record_type": "一般備註",
                    "note": note,
                });
                if let Err(e) = api::post::<_, Value>("/service-records", &body).await {
                    errors.push(format!("一般備註：{}", e));
                }
            }

            submitting.set(false);
            if errors.is_empty() {
                // 全部成功 → 清空草稿與表單
                let _ = SessionStorage::delete(&format!("gr_record_draft_{}", appt_id));
                diet_note.set(String::new());
                activity.set(String::new());
                environment.set(String::new());
                health.set(String::new());
                service_items_checked.set(vec![]);
                record_notes.set(String::new());
                before_photo_file.set(None);
                after_photo_file.set(None);
                before_photo_preview.set(String::new());
                after_photo_preview.set(String::new());
                error.set(String::new());
                msg.set("服務紀錄已全部提交".to_string());
            } else {
                error.set(format!("部分項目儲存失敗：\n{}", errors.join("\n")));
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"服務紀錄"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="grid-2">
                <div class="card">
                    <div class="card-title">"選擇待服務預約"</div>
                    {move || appointments.get().iter().map(|a| {
                        let id = a["appointmentId"].as_i64().unwrap_or_else(|| a["id"].as_i64().unwrap_or(0));
                        let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                        let pet = a["petName"].as_str().unwrap_or("").to_string();
                        let service = a["serviceName"].as_str().unwrap_or("").to_string();
                        let pet_id = a["petId"].as_i64().unwrap_or(0);
                        let no2 = no.clone();
                        let is_selected = selected_appt.get() == id;
                        view! {
                            <div style=move || format!("padding:0.5rem;border-radius:4px;cursor:pointer;margin-bottom:0.25rem;background:{};",
                                if is_selected { "#bee3f8" } else { "#f7fafc" })
                                on:click=move |_| select_appt(id, no2.clone(), pet_id)>
                                <div style="font-weight:600">{format!("{} - {}", pet, service)}</div>
                                <div class="text-muted">{no}</div>
                            </div>
                        }
                    }).collect_view()}
                </div>

                {move || if selected_appt.get() > 0 {
                    view! {
                        <div>
                            {move || if let Some(pet) = pet_info.get() {
                                let special_needs = pet["specialNeeds"].as_array().cloned().unwrap_or_default();
                                view! {
                                    <div>
                                        {if !special_needs.is_empty() {
                                            // Determine which categories are relevant from pet special needs
                                            let has_diet = pet.get("dietNotes").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
                                                || pet.get("specialNeeds").and_then(|v| v.as_array()).map(|a| !a.is_empty()).unwrap_or(false);
                                            let has_med = pet.get("medicationName").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                                            let has_behavior = pet.get("behaviorNotes").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                                            let has_env = pet.get("envTempPref").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
                                                || pet.get("envHumidityPref").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                                            let has_group = pet.get("canGroupHousing").and_then(|v| v.as_bool()).is_some();
                                            // If none specific, show all categories
                                            let show_all = !has_diet && !has_med && !has_behavior && !has_env && !has_group;

                                            view! {
                                                <div>
                                                    <div class="special-needs-box">
                                                        <div class="special-needs-title"><span class="ms">"warning"</span>" 特殊需求注意事項"</div>
                                                        {special_needs.iter().map(|sn| {
                                                            let need_type = sn["needType"].as_str().unwrap_or("").to_string();
                                                            let desc = sn["description"].as_str().unwrap_or("").to_string();
                                                            let severity = sn["severity"].as_str().unwrap_or("").to_string();
                                                            view! {
                                                                <div class="special-need-item">
                                                                    <span class="special-need-label">{need_type}</span>
                                                                    <span class="special-need-value">{format!("[{}] {}", severity, desc)}</span>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>

                                                    // Rule: 美容師須記錄每項特殊需求的達成狀態
                                                    <div class="card" style="margin-top:0.75rem;border:2px solid #f6ad55">
                                                        <div class="card-title" style="color:#c05621"><span class="ms">"assignment"</span>" 特殊需求達成狀態記錄"</div>
                                                        {[
                                                            ("飲食", has_diet || show_all, sn_diet_status, sn_diet_notes),
                                                            ("用藥", has_med || show_all, sn_med_status, sn_med_notes),
                                                            ("行為", has_behavior || show_all, sn_behavior_status, sn_behavior_notes),
                                                            ("環境", has_env || show_all, sn_env_status, sn_env_notes),
                                                            ("群養", has_group || show_all, sn_group_status, sn_group_notes),
                                                        ].into_iter().filter(|(_, show, _, _)| *show).map(|(cat, _, status_sig, notes_sig)| {
                                                            view! {
                                                                <div style="border-bottom:1px solid #e2e8f0;padding:0.5rem 0;margin-bottom:0.5rem">
                                                                    <div class="flex justify-between items-center">
                                                                        <span style="font-weight:600">{cat}</span>
                                                                        <select style="width:auto"
                                                                            on:change=move |e| status_sig.set(event_target_value(&e))>
                                                                            <option value="未確認"
                                                                                selected=move || status_sig.get() == "未確認">"未確認"</option>
                                                                            <option value="已完成"
                                                                                selected=move || status_sig.get() == "已完成">"已完成"</option>
                                                                            <option value="未完成_需說明"
                                                                                selected=move || status_sig.get() == "未完成_需說明">"未完成_需說明"</option>
                                                                        </select>
                                                                    </div>
                                                                    {move || if status_sig.get() == "未完成_需說明" {
                                                                        view! {
                                                                            <input type="text" placeholder="請說明原因（必填）" style="margin-top:0.4rem;width:100%"
                                                                                prop:value=move || notes_sig.get()
                                                                                on:input=move |e| notes_sig.set(event_target_value(&e)) />
                                                                        }.into_any()
                                                                    } else { view! { <span></span> }.into_any() }}
                                                                    <button class="btn btn-primary btn-sm" style="margin-top:0.4rem"
                                                                        on:click=move |_| submit_sn_status(cat, status_sig, notes_sig)>
                                                                        "儲存"
                                                                    </button>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}
                                    </div>
                                }.into_any()
                            } else { view! { <span></span> }.into_any() }}

                            <div class="card">
                                <div class="card-title">"服務項目狀態"</div>
                                {move || service_items.get().iter().map(|item| {
                                    let item_id = item["id"].as_i64().unwrap_or(0);
                                    let svc_name = item["serviceName"].as_str().unwrap_or("").to_string();
                                    let status = item["itemStatus"].as_str()
                                        .or_else(|| item["status"].as_str())
                                        .unwrap_or("待服務").to_string();
                                    let can_start = status == "待服務";
                                    let can_complete = status == "進行中";
                                    view! {
                                        <div class="flex justify-between items-center" style="padding:0.4rem 0;border-bottom:1px solid #e2e8f0">
                                            <span>{svc_name}</span>
                                            <div class="flex gap-1">
                                                <span class="badge badge-blue">{status.clone()}</span>
                                                {if can_start {
                                                    view! {
                                                        <button class="btn btn-primary btn-sm"
                                                            on:click=move |_| do_update_item(item_id, "進行中".to_string())>"開始服務"</button>
                                                    }.into_any()
                                                } else if can_complete {
                                                    view! {
                                                        <button class="btn btn-success btn-sm"
                                                            on:click=move |_| do_update_item(item_id, "已完成".to_string())>"標記完成"</button>
                                                    }.into_any()
                                                } else { view! { <span></span> }.into_any() }}
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>

                            <div class="card">
                                <div class="card-title">"填寫服務紀錄"</div>
                                {move || {
                                    let bt = selected_booking_type.get();
                                    let need_lodging = bt.contains("旅宿");
                                    let need_grooming = bt.contains("美容");
                                    view! {
                                        <div class="text-muted" style="font-size:0.88rem;margin-bottom:0.75rem">
                                            {format!("此預約類型：{}　請完成下方所有必填項目。", if bt.is_empty() {"—".to_string()} else {bt})}
                                        </div>

                                        // ── 旅宿照護紀錄（必填 for 旅宿） ─────────
                                        {if need_lodging {
                                            view! {
                                                <div>
                                                    <div class="record-section-title"><span class="ms">"restaurant"</span>" 飲食活動環境（旅宿必填）"</div>
                                                    <div class="form-group"><label>"飲食狀況"</label>
                                                        <input type="text" placeholder="如：正常進食"
                                                            prop:value=move || diet_note.get()
                                                            on:input=move |e| diet_note.set(event_target_value(&e)) /></div>
                                                    <div class="form-group"><label>"活動狀況"</label>
                                                        <input type="text" placeholder="如：活動量正常"
                                                            prop:value=move || activity.get()
                                                            on:input=move |e| activity.set(event_target_value(&e)) /></div>
                                                    <div class="form-group"><label>"環境狀況"</label>
                                                        <input type="text" placeholder="如：環境溫度適中"
                                                            prop:value=move || environment.get()
                                                            on:input=move |e| environment.set(event_target_value(&e)) /></div>

                                                    <div class="record-section-title" style="margin-top:1rem"><span class="ms">"health_and_safety"</span>" 健康觀察（旅宿必填）"</div>
                                                    <div class="form-group"><label>"健康狀況"</label>
                                                        <textarea rows="3" placeholder="如：狀況良好"
                                                            prop:value=move || health.get()
                                                            on:input=move |e| health.set(event_target_value(&e))></textarea></div>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}

                                        // ── 美容服務紀錄（必填 for 美容） ─────────
                                        {if need_grooming {
                                            view! {
                                                <div style="margin-top:1.25rem">
                                                    <div class="record-section-title"><span class="ms">"checklist"</span>" 美容服務項目（美容必填）"</div>
                                                    <div class="form-group">
                                                        <label>"勾選已完成的服務項目"</label>
                                                        {move || {
                                                            let items = service_items.get();
                                                            let groom_items: Vec<&Value> = items.iter()
                                                                .filter(|it| it["serviceType"].as_str() == Some("美容"))
                                                                .collect();
                                                            if groom_items.is_empty() {
                                                                view! { <p class="text-muted">"（此預約無美容服務項目）"</p> }.into_any()
                                                            } else {
                                                                groom_items.iter().map(|item| {
                                                                    let item_id = item["id"].as_i64().unwrap_or(0);
                                                                    let svc_name = item["serviceName"].as_str().unwrap_or("").to_string();
                                                                    let price = item["price"].as_i64().unwrap_or(0);
                                                                    let is_checked = move || service_items_checked.get().contains(&item_id);
                                                                    view! {
                                                                        <label style="display:flex;align-items:center;gap:0.6rem;padding:0.4rem 0;cursor:pointer">
                                                                            <input type="checkbox"
                                                                                prop:checked=is_checked
                                                                                on:change=move |_| {
                                                                                    let mut v = service_items_checked.get();
                                                                                    if v.contains(&item_id) { v.retain(|&x| x != item_id); }
                                                                                    else { v.push(item_id); }
                                                                                    service_items_checked.set(v);
                                                                                } />
                                                                            <span>{svc_name}</span>
                                                                            <span class="text-muted" style="font-size:0.85rem">{format!("NT${}", price)}</span>
                                                                        </label>
                                                                    }
                                                                }).collect_view().into_any()
                                                            }
                                                        }}
                                                    </div>

                                                    <div class="record-section-title" style="margin-top:1rem"><span class="ms">"photo_camera"</span>" 美容前後對比照（美容必填）"</div>
                                                    <div class="form-group">
                                                        <label>"美容前照片"</label>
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
                                                                                before_photo_preview.set(url);
                                                                                before_photo_file.set(Some(file));
                                                                            }
                                                                        }
                                                                    } />
                                                            </label>
                                                            {move || {
                                                                let name = before_photo_file.get().map(|f| f.name()).unwrap_or_default();
                                                                if name.is_empty() { view! { <span class="photo-filename text-muted">"未選擇"</span> }.into_any() }
                                                                else { view! { <span class="photo-filename">{name}</span> }.into_any() }
                                                            }}
                                                        </div>
                                                        {move || if !before_photo_preview.get().is_empty() {
                                                            view! { <img src=before_photo_preview.get() style="max-width:160px;max-height:120px;margin-top:0.4rem;border-radius:6px" /> }.into_any()
                                                        } else { view! { <span></span> }.into_any() }}
                                                    </div>
                                                    <div class="form-group">
                                                        <label>"美容後照片"</label>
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
                                                                                after_photo_preview.set(url);
                                                                                after_photo_file.set(Some(file));
                                                                            }
                                                                        }
                                                                    } />
                                                            </label>
                                                            {move || {
                                                                let name = after_photo_file.get().map(|f| f.name()).unwrap_or_default();
                                                                if name.is_empty() { view! { <span class="photo-filename text-muted">"未選擇"</span> }.into_any() }
                                                                else { view! { <span class="photo-filename">{name}</span> }.into_any() }
                                                            }}
                                                        </div>
                                                        {move || if !after_photo_preview.get().is_empty() {
                                                            view! { <img src=after_photo_preview.get() style="max-width:160px;max-height:120px;margin-top:0.4rem;border-radius:6px" /> }.into_any()
                                                        } else { view! { <span></span> }.into_any() }}
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else { view! { <span></span> }.into_any() }}

                                        // ── 一般備註（選填） ─────────
                                        <div style="margin-top:1.25rem">
                                            <div class="record-section-title"><span class="ms">"sticky_note_2"</span>" 一般備註（選填）"</div>
                                            <div class="form-group"><label>"備註內容（如需補充，可填）"</label>
                                                <textarea rows="2"
                                                    prop:value=move || record_notes.get()
                                                    on:input=move |e| record_notes.set(event_target_value(&e))></textarea></div>
                                        </div>

                                        // ── 缺漏項目提示 + 統一提交 ─────────
                                        {move || {
                                            let m = missing_fields.get();
                                            if m.is_empty() { return view! { <span></span> }.into_any(); }
                                            view! {
                                                <div class="alert alert-error" style="margin-top:1rem">
                                                    <div style="font-weight:700;margin-bottom:0.3rem">"以下必填欄位尚未完成："</div>
                                                    <ul style="margin:0;padding-left:1.2rem">
                                                        {m.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}
                                                    </ul>
                                                </div>
                                            }.into_any()
                                        }}

                                        <div style="margin-top:1.25rem;display:flex;align-items:center;gap:0.8rem">
                                            <button class="btn btn-success"
                                                style="white-space:nowrap;flex-shrink:0"
                                                prop:disabled=move || submitting.get()
                                                on:click=do_submit_all>
                                                {move || if submitting.get() {"提交中..."} else {"提交紀錄"}}
                                            </button>
                                            <span class="text-muted" style="font-size:0.8rem;white-space:nowrap">
                                                "表單會自動保留草稿，切到別頁再回來也不會遺失（照片需重新選擇）"
                                            </span>
                                        </div>
                                    }
                                }}
                            </div>
                        </div>
                    }.into_any()
                } else { view! { <span></span> }.into_any() }}
            </div>
        </div>
    }
}

fn fmt_epoch_ymd(ms: i64) -> String {
    if ms <= 0 { return String::new(); }
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    format!("{:04}-{:02}-{:02}",
        d.get_full_year(), d.get_month()+1, d.get_date())
}

// pet_emoji 已淘汰：請改用 crate::pages::pet_visual::breed_image。
// 此函式保留作為 fallback 文字 icon（若未來需要在某些 inline 位置顯示）。
#[allow(dead_code)]
fn pet_emoji(pet_type: &str) -> &'static str {
    match pet_type {
        "貓" => "🐱",
        "狗" => "🐶",
        "兔子" => "🐰",
        "倉鼠" => "🐹",
        "天竺鼠" => "🐹",
        _ => "🐾",
    }
}

/// 將 service_records.content_json 拆成 (label, value) pairs 給 UI 顯示。
/// 後端寫入時是依 record_type 把表單欄位塞進 map，這邊根據型別解開。
fn pretty_record_fields(record_type: &str, content_json: &str) -> Vec<(String, String)> {
    if content_json.is_empty() { return vec![]; }
    let v: serde_json::Value = match serde_json::from_str(content_json) {
        Ok(v) => v,
        Err(_) => return vec![("內容".to_string(), content_json.to_string())],
    };
    let get = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let mut out = vec![];
    match record_type {
        "飲食活動環境" => {
            let d = get("diet_note");
            let a = get("activity");
            let e = get("environment");
            if !d.is_empty() { out.push(("飲食狀況".to_string(), d)); }
            if !a.is_empty() { out.push(("活動狀況".to_string(), a)); }
            if !e.is_empty() { out.push(("環境狀況".to_string(), e)); }
        }
        "健康觀察" => {
            let h = get("health");
            if !h.is_empty() { out.push(("健康狀況".to_string(), h)); }
        }
        "美容服務項目" => {
            let s = get("service_items");
            if !s.is_empty() { out.push(("已完成項目".to_string(), s)); }
        }
        "美容前後照" => {
            // 內容本身為空；照片由 before_photo_urls / after_photo_urls 欄位呈現
        }
        "一般備註" => {
            let n = get("note");
            if !n.is_empty() { out.push(("備註".to_string(), n)); }
        }
        _ => {
            // 未知型別 → 直接列每個鍵值
            if let Some(obj) = v.as_object() {
                for (k, val) in obj {
                    let s = val.as_str().map(|s| s.to_string()).unwrap_or_else(|| val.to_string());
                    if !s.is_empty() { out.push((k.clone(), s)); }
                }
            }
        }
    }
    out
}

/// 美容師查看自己服務過的寵物（以寵物為單位整理紀錄）
#[component]
fn GroomerPets(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let _ = user;
    let pets: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_pet_id = RwSignal::new(0i64);
    let detail: RwSignal<Option<Value>> = RwSignal::new(None);
    let loading_detail = RwSignal::new(false);
    let error = RwSignal::new(String::new());

    let load_pets = move || {
        spawn_local(async move {
            match api::get::<Value>("/groomers/me/pets").await {
                Ok(v) => pets.set(v.as_array().cloned().unwrap_or_default()),
                Err(e) => error.set(e),
            }
        });
    };
    load_pets();

    let pick_pet = move |pet_id: i64| {
        selected_pet_id.set(pet_id);
        detail.set(None);
        loading_detail.set(true);
        error.set(String::new());
        spawn_local(async move {
            match api::get::<Value>(&format!("/groomers/me/pets/{}", pet_id)).await {
                Ok(v) => detail.set(Some(v)),
                Err(e) => error.set(e),
            }
            loading_detail.set(false);
        });
    };

    view! {
        <div>
            <h1 class="page-title">"我服務過的寵物"</h1>
            <div class="text-muted" style="margin-bottom:0.75rem;font-size:0.88rem">
                "以下列出曾被分派給你（含待服務）的寵物，點擊任一隻可看你為他/她留下的服務紀錄與異常回報。"
            </div>
            {move || if !error.get().is_empty() {
                view! { <div class="alert alert-error">{error.get()}</div> }.into_any()
            } else { view! { <span></span> }.into_any() }}

            {move || if pets.get().is_empty() {
                view! { <div class="alert alert-info">"目前還沒有你服務過的寵物"</div> }.into_any()
            } else {
                view! {
                    <div class="grid-2">
                        <div>
                            {move || pets.get().iter().map(|p| {
                                let id = p["id"].as_i64().unwrap_or(0);
                                let name = p["name"].as_str().unwrap_or("").to_string();
                                let pet_type = p["petType"].as_str().unwrap_or("").to_string();
                                let breed = p["breed"].as_str().unwrap_or("").to_string();
                                let owner = p["ownerName"].as_str().unwrap_or("").to_string();
                                let owner_phone = p["ownerPhone"].as_str().unwrap_or("").to_string();
                                let last_seen = p["lastSeenAt"].as_i64().unwrap_or(0);
                                let appt_count = p["appointmentCount"].as_i64().unwrap_or(0);
                                let has_sn = p["hasSpecialNeeds"].as_bool().unwrap_or(false);
                                let photo_url = media_url(p["photoUrl"].as_str().unwrap_or(""));
                                let icon_src = if photo_url.is_empty() { breed_image(&pet_type, &breed).to_string() } else { photo_url };
                                let selected = selected_pet_id.get() == id;
                                let card_style = if selected {
                                    "padding:0.85rem;margin-bottom:0.5rem;cursor:pointer;border:2px solid var(--sage-dark)"
                                } else {
                                    "padding:0.85rem;margin-bottom:0.5rem;cursor:pointer;border:1px solid var(--latte)"
                                };
                                view! {
                                    <div class="card" style=card_style
                                        on:click=move |_| pick_pet(id)>
                                        <div class="flex justify-between items-center">
                                            <div style="display:flex;align-items:center;gap:0.6rem">
                                                <img src=icon_src style="width:48px;height:48px;border-radius:50%;object-fit:cover;flex-shrink:0" />
                                                <div>
                                                <div style="font-weight:700;font-size:1.05rem">
                                                    {name.clone()}
                                                    " "
                                                    <span class="badge badge-gray" style="margin-left:0.3rem">{pet_type.clone()}</span>
                                                    {if has_sn {
                                                        view! { <span class="badge badge-orange" style="margin-left:0.3rem"><span class="ms">"warning"</span>" 特殊需求"</span> }.into_any()
                                                    } else { view! { <span></span> }.into_any() }}
                                                </div>
                                                <div class="text-muted" style="font-size:0.85rem;margin-top:0.25rem">
                                                    {format!("飼主：{}（{}）", owner, owner_phone)}
                                                </div>
                                                {if !breed.is_empty() {
                                                    view! { <div class="text-muted" style="font-size:0.8rem">{format!("品種：{}", breed)}</div> }.into_any()
                                                } else { view! { <span></span> }.into_any() }}
                                                </div>
                                            </div>
                                            <div style="text-align:right">
                                                <div style="font-weight:600;color:var(--sage-dark)">{format!("{} 次預約", appt_count)}</div>
                                                <div class="text-muted" style="font-size:0.75rem">{format!("最近：{}", fmt_epoch_ymd(last_seen))}</div>
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>

                        <div>
                            {move || {
                                if loading_detail.get() {
                                    return view! { <div class="loading">"載入中..."</div> }.into_any();
                                }
                                let Some(d) = detail.get() else {
                                    return view! { <div class="empty-hint">"點選左側任一寵物以查看詳情"</div> }.into_any();
                                };
                                let pet = d["pet"].clone();
                                let pet_name = pet["name"].as_str().unwrap_or("").to_string();
                                let pet_type = pet["petType"].as_str().unwrap_or("").to_string();
                                let breed = pet["breed"].as_str().unwrap_or("").to_string();
                                let age = pet["age"].as_i64().map(|n| format!("{} 歲", n)).unwrap_or_else(|| "—".to_string());
                                let owner = pet["ownerName"].as_str().unwrap_or("").to_string();
                                let owner_phone = pet["ownerPhone"].as_str().unwrap_or("").to_string();
                                let appts = d["appointments"].as_array().cloned().unwrap_or_default();
                                let records = d["serviceRecords"].as_array().cloned().unwrap_or_default();
                                let incidents = d["incidents"].as_array().cloned().unwrap_or_default();

                                let pet_photo = media_url(pet["photoUrl"].as_str().unwrap_or(""));
                                let detail_icon = if pet_photo.is_empty() { breed_image(&pet_type, &breed).to_string() } else { pet_photo };
                                view! {
                                    <div class="card">
                                        <div class="card-title" style="display:flex;align-items:center;gap:0.5rem">
                                            <img src=detail_icon style="width:40px;height:40px;border-radius:50%;object-fit:cover" />
                                            <span>{pet_name.clone()}</span>
                                            <span class="badge badge-gray" style="margin-left:0.4rem">{pet_type.clone()}</span>
                                        </div>
                                        <div class="text-muted" style="font-size:0.88rem;margin-bottom:0.75rem">
                                            {format!("飼主：{}（{}）　品種：{}　年齡：{}", owner, owner_phone,
                                                if breed.is_empty() { "—".to_string() } else { breed }, age)}
                                        </div>

                                        <div class="section-title" style="margin-top:0.5rem">
                                            <span class="ms">"event"</span>" 我服務過的預約 "
                                            <span class="text-muted" style="font-weight:400;font-size:0.85rem">{format!("({} 筆)", appts.len())}</span>
                                        </div>
                                        {if appts.is_empty() {
                                            view! { <div class="empty-hint">"無紀錄"</div> }.into_any()
                                        } else {
                                            view! {
                                                <div>
                                                    {appts.iter().map(|a| {
                                                        let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                                                        let bt = a["bookingType"].as_str().unwrap_or("").to_string();
                                                        let st = a["status"].as_str().unwrap_or("").to_string();
                                                        let svc = a["serviceAt"].as_i64().unwrap_or(0);
                                                        let ci = a["checkInAt"].as_i64().unwrap_or(0);
                                                        let co = a["checkOutAt"].as_i64().unwrap_or(0);
                                                        let when = if svc > 0 { fmt_epoch_ymd(svc) } else { fmt_epoch_ymd(ci) };
                                                        let summary = format!("{}　{}　({})", no, when, bt);
                                                        view! {
                                                            <details class="collapsible-item">
                                                                <summary class="collapsible-summary">{summary}</summary>
                                                                <div class="collapsible-body">
                                                                    <div class="kv-row"><span class="kv-label">"狀態"</span><span class="kv-value">{st}</span></div>
                                                                    <div class="kv-row"><span class="kv-label">"類型"</span><span class="kv-value">{bt}</span></div>
                                                                    {if svc > 0 {
                                                                        view! { <div class="kv-row"><span class="kv-label">"美容時段"</span><span class="kv-value">{fmt_epoch_ymd(svc)}</span></div> }.into_any()
                                                                    } else { view! { <span></span> }.into_any() }}
                                                                    {if ci > 0 {
                                                                        view! { <div class="kv-row"><span class="kv-label">"入住"</span><span class="kv-value">{fmt_epoch_ymd(ci)}</span></div> }.into_any()
                                                                    } else { view! { <span></span> }.into_any() }}
                                                                    {if co > 0 {
                                                                        view! { <div class="kv-row"><span class="kv-label">"退房"</span><span class="kv-value">{fmt_epoch_ymd(co)}</span></div> }.into_any()
                                                                    } else { view! { <span></span> }.into_any() }}
                                                                </div>
                                                            </details>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }}

                                        <div class="section-title" style="margin-top:1rem">
                                            <span class="ms">"edit_note"</span>" 我留下的服務紀錄 "
                                            <span class="text-muted" style="font-weight:400;font-size:0.85rem">{format!("({} 筆)", records.len())}</span>
                                        </div>
                                        {if records.is_empty() {
                                            view! { <div class="empty-hint">"無紀錄"</div> }.into_any()
                                        } else {
                                            view! {
                                                <div>
                                                    {records.iter().map(|r| {
                                                        let no = r["appointmentNo"].as_str().unwrap_or("").to_string();
                                                        let rt = r["recordType"].as_str().unwrap_or("").to_string();
                                                        let content = r["contentJson"].as_str().unwrap_or("").to_string();
                                                        let before_urls = r["beforePhotoUrls"].as_str().unwrap_or("").to_string();
                                                        let after_urls = r["afterPhotoUrls"].as_str().unwrap_or("").to_string();
                                                        let when = r["completedAt"].as_i64().map(fmt_epoch_ymd).unwrap_or_default();
                                                        let fields = pretty_record_fields(&rt, &content);
                                                        let summary = format!("{}　{}　{}", rt, no, when);
                                                        view! {
                                                            <details class="collapsible-item">
                                                                <summary class="collapsible-summary">{summary}</summary>
                                                                <div class="collapsible-body">
                                                                    {fields.into_iter().map(|(label, value)| view! {
                                                                        <div class="kv-row">
                                                                            <span class="kv-label">{label}</span>
                                                                            <span class="kv-value">{value}</span>
                                                                        </div>
                                                                    }).collect_view()}
                                                                    {if !before_urls.is_empty() {
                                                                        view! {
                                                                            <div class="kv-row">
                                                                                <span class="kv-label">"美容前"</span>
                                                                                <span class="kv-value">
                                                                                    <img src=before_urls.clone() style="max-width:140px;max-height:100px;border-radius:6px" />
                                                                                </span>
                                                                            </div>
                                                                        }.into_any()
                                                                    } else { view! { <span></span> }.into_any() }}
                                                                    {if !after_urls.is_empty() {
                                                                        view! {
                                                                            <div class="kv-row">
                                                                                <span class="kv-label">"美容後"</span>
                                                                                <span class="kv-value">
                                                                                    <img src=after_urls.clone() style="max-width:140px;max-height:100px;border-radius:6px" />
                                                                                </span>
                                                                            </div>
                                                                        }.into_any()
                                                                    } else { view! { <span></span> }.into_any() }}
                                                                </div>
                                                            </details>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }}

                                        <div class="section-title" style="margin-top:1rem">
                                            <span class="ms">"warning"</span>" 我提交過的異常回報 "
                                            <span class="text-muted" style="font-weight:400;font-size:0.85rem">{format!("({} 筆)", incidents.len())}</span>
                                        </div>
                                        {if incidents.is_empty() {
                                            view! { <div class="empty-hint">"無紀錄"</div> }.into_any()
                                        } else {
                                            view! {
                                                <div>
                                                    {incidents.iter().map(|inc| {
                                                        let no = inc["appointmentNo"].as_str().unwrap_or("").to_string();
                                                        let sev = inc["severity"].as_str().unwrap_or("").to_string();
                                                        let content = inc["content"].as_str().unwrap_or("").to_string();
                                                        let ack = inc["acknowledgedByFrontDesk"].as_bool().unwrap_or(false);
                                                        let when = inc["createdAt"].as_i64().map(fmt_epoch_ymd).unwrap_or_default();
                                                        let ack_label = if ack { "已確認" } else { "未確認" };
                                                        let summary = format!("{}　{}　[{}] {}", no, when, sev, ack_label);
                                                        view! {
                                                            <details class="collapsible-item">
                                                                <summary class="collapsible-summary">{summary}</summary>
                                                                <div class="collapsible-body">
                                                                    <div class="kv-row"><span class="kv-label">"嚴重度"</span><span class="kv-value">{sev}</span></div>
                                                                    <div class="kv-row"><span class="kv-label">"確認狀態"</span><span class="kv-value">{ack_label.to_string()}</span></div>
                                                                    <div class="kv-row"><span class="kv-label">"提交時間"</span><span class="kv-value">{when}</span></div>
                                                                    <div class="kv-row"><span class="kv-label">"內容"</span><span class="kv-value">{content}</span></div>
                                                                </div>
                                                            </details>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn GroomerIncidents(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let appointments: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let selected_appt_id = RwSignal::new(0i64);
    let severity = RwSignal::new("輕微".to_string());
    let description = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let msg = RwSignal::new(String::new());

    spawn_local(async move {
        if let Ok(v) = api::get::<Value>("/groomers/schedule").await {
            let appts = v["appointments"].as_array().cloned().unwrap_or_default();
            appointments.set(appts);
        }
    });

    let do_submit = move |_| {
        let appt_id = selected_appt_id.get();
        let desc = description.get();
        if appt_id == 0 || desc.is_empty() {
            error.set("請選擇預約並填寫描述".to_string()); return;
        }
        spawn_local(async move {
            let body = json!({ "appointment_id": appt_id, "severity": severity.get(), "content": desc });
            match api::post::<_, Value>("/incidents", &body).await {
                Ok(_) => { msg.set("異常回報已提交".to_string()); description.set(String::new()); }
                Err(e) => error.set(e),
            }
        });
    };

    view! {
        <div>
            <h1 class="page-title">"提交異常回報"</h1>
            {move || if !error.get().is_empty() { view! { <div class="alert alert-error">{error.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}
            {move || if !msg.get().is_empty() { view! { <div class="alert alert-success">{msg.get()}</div> }.into_any() } else { view! { <span></span> }.into_any() }}

            <div class="card">
                <div class="form-group"><label>"選擇預約"</label>
                    <select on:change=move |e| {
                        let v = event_target_value(&e);
                        selected_appt_id.set(v.parse::<i64>().unwrap_or(0));
                    }>
                        <option value="0">"-- 選擇預約 --"</option>
                        {move || appointments.get().iter().map(|a| {
                            let id = a["appointmentId"].as_i64().unwrap_or(0);
                            let no = a["appointmentNo"].as_str().unwrap_or("").to_string();
                            let pet = a["petName"].as_str().unwrap_or("").to_string();
                            view! { <option value=id.to_string()>{format!("{} - {}", no, pet)}</option> }
                        }).collect_view()}
                    </select>
                </div>
                <div class="form-group"><label>"嚴重程度"</label>
                    <select on:change=move |e| severity.set(event_target_value(&e))>
                        <option value="輕微">"輕微 - 輕微異常"</option>
                        <option value="中度">"中度 - 需要關注"</option>
                        <option value="嚴重">"嚴重 - 緊急情況"</option>
                    </select>
                </div>
                <div class="form-group"><label>"異常描述 *"</label>
                    <textarea rows="4" placeholder="請詳細描述異常情況..."
                        on:input=move |e| description.set(event_target_value(&e))></textarea></div>
                <button class="btn btn-danger" on:click=do_submit>"提交異常回報"</button>
            </div>
        </div>
    }
}
