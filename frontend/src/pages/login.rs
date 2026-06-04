use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;
use gloo_storage::{LocalStorage, Storage};
use crate::{CurrentUser, api};

fn nav_to(path: &str) {
    let window = web_sys::window().unwrap();
    let _ = window.location().set_href(path);
}

fn validate_account_format(v: &str) -> Option<String> {
    if v.is_empty() { return Some("帳號不可為空".into()); }
    if v.len() < 4 || v.len() > 20 { return Some("帳號須為 4–20 字元".into()); }
    if !v.chars().all(|c| c.is_ascii_alphanumeric()) { return Some("帳號只能包含英文字母與數字".into()); }
    None
}

fn validate_phone_format(v: &str) -> Option<String> {
    if v.is_empty() { return Some("電話不可為空".into()); }
    let digits: String = v.chars().filter(|c| c.is_ascii_digit()).collect();
    if !v.starts_with("09") || digits.len() != 10 {
        return Some("電話須為台灣手機格式（09開頭，共10碼）".into());
    }
    None
}

fn validate_password_format(v: &str) -> Option<String> {
    if v.len() < 8 { return Some("密碼須至少 8 字元".into()); }
    if !v.chars().any(|c| c.is_ascii_uppercase()) { return Some("密碼須包含至少一個大寫字母".into()); }
    if !v.chars().any(|c| c.is_ascii_lowercase()) { return Some("密碼須包含至少一個小寫字母".into()); }
    if !v.chars().any(|c| c.is_ascii_digit()) { return Some("密碼須包含至少一個數字".into()); }
    None
}

#[component]
fn FieldError(err: RwSignal<Option<String>>) -> impl IntoView {
    view! {
        {move || match err.get() {
            Some(e) => view! { <span class="field-error">{e}</span> }.into_any(),
            None => view! { <span></span> }.into_any(),
        }}
    }
}

#[component]
fn PasswordInput(
    placeholder: &'static str,
    on_input: Box<dyn Fn(web_sys::Event)>,
    #[prop(optional)] on_blur: Option<Box<dyn Fn(web_sys::FocusEvent)>>,
    #[prop(optional)] on_keydown: Option<Box<dyn Fn(web_sys::KeyboardEvent)>>,
) -> impl IntoView {
    let show = RwSignal::new(false);
    let on_blur_rc: std::rc::Rc<Option<Box<dyn Fn(web_sys::FocusEvent)>>> = std::rc::Rc::new(on_blur);
    let on_keydown_rc: std::rc::Rc<Option<Box<dyn Fn(web_sys::KeyboardEvent)>>> = std::rc::Rc::new(on_keydown);
    view! {
        <div class="password-input-wrap">
            <input
                type=move || if show.get() { "text" } else { "password" }
                placeholder=placeholder
                on:input=on_input
                on:blur={
                    let ob = on_blur_rc.clone();
                    move |e: web_sys::FocusEvent| { if let Some(f) = ob.as_ref() { f(e); } }
                }
                on:keydown={
                    let ok = on_keydown_rc.clone();
                    move |e: web_sys::KeyboardEvent| { if let Some(f) = ok.as_ref() { f(e); } }
                }
            />
            <button type="button" class="password-toggle" tabindex="-1"
                on:click=move |_| show.update(|v| *v = !*v)>
                {move || if show.get() { "🙈" } else { "👁" }}
            </button>
        </div>
    }
}

/// Feature: 登入, 會員註冊, 忘記密碼, 建立新客戶(首次帳號設定)
#[component]
pub fn LoginPage(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let tab = RwSignal::new("login".to_string());

    // login fields
    let login_account = RwSignal::new(String::new());
    let login_password = RwSignal::new(String::new());

    // register fields
    let reg_name = RwSignal::new(String::new());
    let reg_account = RwSignal::new(String::new());
    let reg_password = RwSignal::new(String::new());
    let reg_confirm_password = RwSignal::new(String::new());
    let reg_phone = RwSignal::new(String::new());

    // register field errors
    let reg_name_err: RwSignal<Option<String>> = RwSignal::new(None);
    let reg_account_err: RwSignal<Option<String>> = RwSignal::new(None);
    let reg_password_err: RwSignal<Option<String>> = RwSignal::new(None);
    let reg_confirm_err: RwSignal<Option<String>> = RwSignal::new(None);
    let reg_phone_err: RwSignal<Option<String>> = RwSignal::new(None);

    // forgot password fields
    let forgot_phone = RwSignal::new(String::new());
    let reset_new_password = RwSignal::new(String::new());
    let reset_confirm_password = RwSignal::new(String::new());
    let forgot_step = RwSignal::new(1i32);

    // setup account fields
    let setup_phone = RwSignal::new(String::new());
    let setup_username = RwSignal::new(String::new());
    let setup_password = RwSignal::new(String::new());
    let setup_confirm_password = RwSignal::new(String::new());

    // setup field errors
    let setup_phone_err: RwSignal<Option<String>> = RwSignal::new(None);
    let setup_username_err: RwSignal<Option<String>> = RwSignal::new(None);
    let setup_password_err: RwSignal<Option<String>> = RwSignal::new(None);
    let setup_confirm_err: RwSignal<Option<String>> = RwSignal::new(None);

    let error_msg = RwSignal::new(String::new());
    let success_msg = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let reg_submit_attempts = RwSignal::new(0u32);

    if user.get_untracked().is_some() {
        nav_to("/dashboard");
        return view! { <div></div> }.into_any();
    }

    // Rule: 帳號密碼正確，登入成功後依角色導向對應介面
    let submit_login = move || {
        let acc = login_account.get();
        let pwd = login_password.get();
        if acc.is_empty() || pwd.is_empty() {
            error_msg.set("請輸入帳號和密碼".to_string());
            return;
        }
        if loading.get() { return; }
        loading.set(true);
        error_msg.set(String::new());
        spawn_local(async move {
            let body = json!({ "username": acc, "password": pwd });
            match api::post::<_, serde_json::Value>("/auth/login", &body).await {
                Ok(resp) => {
                    if let Some(token) = resp["sessionToken"].as_str() {
                        let _ = LocalStorage::set("session_token", token.to_string());
                    }
                    let is_first = resp["isFirstLogin"].as_bool().unwrap_or(false);
                    if let Some(redirect) = resp.get("redirectTo").and_then(|r| r.as_str()) {
                        if redirect == "first-change-password" {
                            let cu = CurrentUser {
                                user_id: resp["userId"].as_i64().unwrap_or(0),
                                name: resp["name"].as_str().unwrap_or("").to_string(),
                                role: resp["role"].as_str().unwrap_or("").to_string(),
                                account: acc.clone(),
                                is_first_login: is_first,
                            };
                            let _ = LocalStorage::set("current_user", serde_json::to_string(&cu).unwrap());
                            user.set(Some(cu));
                            nav_to("/first-change-password");
                            return;
                        }
                    }
                    let cu = CurrentUser {
                        user_id: resp["userId"].as_i64().unwrap_or(0),
                        name: resp["name"].as_str().unwrap_or("").to_string(),
                        role: resp["role"].as_str().unwrap_or("").to_string(),
                        account: acc.clone(),
                        is_first_login: is_first,
                    };
                    let _ = LocalStorage::set("current_user", serde_json::to_string(&cu).unwrap());
                    user.set(Some(cu));
                    nav_to("/dashboard");
                }
                Err(e) => { error_msg.set(e); loading.set(false); }
            }
        });
    };

    // Adapters: click → submit_login(); Enter keydown → submit_login()
    let do_login = move |_| submit_login();
    let on_login_keydown = move |e: web_sys::KeyboardEvent| {
        if e.key() == "Enter" {
            e.prevent_default();
            submit_login();
        }
    };

    // ── Register blur handlers ──────────────────────────────────────────────

    let on_reg_name_blur = move |_| {
        let v = reg_name.get();
        reg_name_err.set(if v.is_empty() { Some("姓名不可為空".into()) } else { None });
    };

    let on_reg_account_blur = move |_| {
        let v = reg_account.get();
        if let Some(e) = validate_account_format(&v) {
            reg_account_err.set(Some(e));
            return;
        }
        reg_account_err.set(Some("確認中…".into()));
        spawn_local(async move {
            match api::get::<serde_json::Value>(&format!("/auth/check-account?username={}", v)).await {
                Ok(r) => {
                    if r["available"].as_bool().unwrap_or(false) {
                        reg_account_err.set(None);
                    } else {
                        reg_account_err.set(Some(r["message"].as_str().unwrap_or("帳號不可用").to_string()));
                    }
                }
                Err(_) => { reg_account_err.set(None); }
            }
        });
    };

    let on_reg_password_blur = move |_: web_sys::FocusEvent| {
        let v = reg_password.get();
        reg_password_err.set(validate_password_format(&v));
    };

    let on_reg_confirm_blur = move |_: web_sys::FocusEvent| {
        let pwd = reg_password.get();
        let cpwd = reg_confirm_password.get();
        if cpwd.is_empty() {
            reg_confirm_err.set(Some("請再次輸入密碼".into()));
        } else if pwd != cpwd {
            reg_confirm_err.set(Some("確認密碼與密碼不符".into()));
        } else {
            reg_confirm_err.set(None);
        }
    };

    let on_reg_phone_blur = move |_| {
        let v = reg_phone.get();
        if let Some(e) = validate_phone_format(&v) {
            reg_phone_err.set(Some(e));
            return;
        }
        reg_phone_err.set(Some("確認中…".into()));
        spawn_local(async move {
            match api::get::<serde_json::Value>(&format!("/auth/check-phone?phone={}", v)).await {
                Ok(r) => {
                    if r["available"].as_bool().unwrap_or(false) {
                        reg_phone_err.set(None);
                    } else {
                        reg_phone_err.set(Some(r["message"].as_str().unwrap_or("電話不可用").to_string()));
                    }
                }
                Err(_) => { reg_phone_err.set(None); }
            }
        });
    };

    // Feature: 會員註冊
    let do_register = move |_| {
        let nm = reg_name.get();
        let acc = reg_account.get();
        let pwd = reg_password.get();
        let cpwd = reg_confirm_password.get();
        let ph = reg_phone.get();

        // 強制觸發所有未 blur 過的欄位驗證（補足使用者跳過欄位的情況）
        if nm.is_empty() { reg_name_err.set(Some("姓名不可為空".into())); }
        if let Some(e) = validate_account_format(&acc) { reg_account_err.set(Some(e)); }
        if let Some(e) = validate_password_format(&pwd) { reg_password_err.set(Some(e)); }
        if cpwd.is_empty() || pwd != cpwd { reg_confirm_err.set(Some(if cpwd.is_empty() { "請再次輸入密碼".into() } else { "確認密碼與密碼不符".into() })); }
        if let Some(e) = validate_phone_format(&ph) { reg_phone_err.set(Some(e)); }

        // 若任何欄位有 inline 錯誤，阻止送出；超過兩次仍有錯誤才加頂部 alert
        let has_inline_err = reg_name_err.get().is_some()
            || reg_account_err.get().is_some()
            || reg_password_err.get().is_some()
            || reg_confirm_err.get().is_some()
            || reg_phone_err.get().is_some();
        if has_inline_err {
            let attempts = reg_submit_attempts.get() + 1;
            reg_submit_attempts.set(attempts);
            if attempts >= 2 {
                error_msg.set("請修正以下欄位的錯誤後再送出".to_string());
            }
            return;
        }
        reg_submit_attempts.set(0);

        loading.set(true);
        error_msg.set(String::new());
        success_msg.set(String::new());
        spawn_local(async move {
            let body = json!({
                "username": acc,
                "password": pwd,
                "confirm_password": cpwd,
                "name": nm,
                "phone": ph
            });
            match api::post::<_, serde_json::Value>("/auth/register", &body).await {
                Ok(resp) => {
                    // Auto-login after register
                    if let Some(token) = resp["sessionToken"].as_str() {
                        let _ = LocalStorage::set("session_token", token.to_string());
                        let cu = crate::CurrentUser {
                            user_id: resp["userId"].as_i64().unwrap_or(0),
                            name: resp["name"].as_str().unwrap_or(&nm).to_string(),
                            role: "Member".to_string(),
                            account: acc.clone(),
                            is_first_login: true,
                        };
                        let _ = LocalStorage::set("current_user", serde_json::to_string(&cu).unwrap());
                        user.set(Some(cu));
                        nav_to("/dashboard");
                    } else {
                        success_msg.set("註冊成功！請使用帳號登入".to_string());
                        tab.set("login".to_string());
                        loading.set(false);
                    }
                }
                Err(e) => { error_msg.set(e); loading.set(false); }
            }
        });
    };

    // Feature: 忘記密碼
    let do_forgot_verify = move |_| {
        let ph = forgot_phone.get();
        if ph.is_empty() { error_msg.set("請輸入手機號碼".to_string()); return; }
        loading.set(true);
        error_msg.set(String::new());
        spawn_local(async move {
            let body = json!({ "phone": ph });
            match api::post::<_, serde_json::Value>("/auth/forgot-password", &body).await {
                Ok(_) => {
                    success_msg.set("電話確認成功，請設定新密碼".to_string());
                    forgot_step.set(2);
                }
                Err(e) => { error_msg.set(e); }
            }
            loading.set(false);
        });
    };

    let do_reset_password = move |_| {
        let ph = forgot_phone.get();
        let np = reset_new_password.get();
        let cp = reset_confirm_password.get();
        if np.len() < 8 { error_msg.set("新密碼須至少 8 字元".to_string()); return; }
        if np != cp { error_msg.set("確認密碼與新密碼不符".to_string()); return; }
        loading.set(true);
        error_msg.set(String::new());
        spawn_local(async move {
            let body = json!({ "phone": ph, "new_password": np, "confirm_password": cp });
            match api::post::<_, serde_json::Value>("/auth/reset-password", &body).await {
                Ok(_) => {
                    success_msg.set("密碼重設成功！請使用新密碼登入".to_string());
                    tab.set("login".to_string());
                    forgot_step.set(1);
                }
                Err(e) => { error_msg.set(e); }
            }
            loading.set(false);
        });
    };

    // ── Setup-account blur handlers ─────────────────────────────────────────

    let on_setup_phone_blur = move |_| {
        let v = setup_phone.get();
        setup_phone_err.set(validate_phone_format(&v));
    };

    let on_setup_username_blur = move |_| {
        let v = setup_username.get();
        if let Some(e) = validate_account_format(&v) {
            setup_username_err.set(Some(e));
            return;
        }
        setup_username_err.set(Some("確認中…".into()));
        spawn_local(async move {
            match api::get::<serde_json::Value>(&format!("/auth/check-account?username={}", v)).await {
                Ok(r) => {
                    if r["available"].as_bool().unwrap_or(false) {
                        setup_username_err.set(None);
                    } else {
                        setup_username_err.set(Some(r["message"].as_str().unwrap_or("帳號不可用").to_string()));
                    }
                }
                Err(_) => { setup_username_err.set(None); }
            }
        });
    };

    let on_setup_password_blur = move |_: web_sys::FocusEvent| {
        let v = setup_password.get();
        setup_password_err.set(validate_password_format(&v));
    };

    let on_setup_confirm_blur = move |_: web_sys::FocusEvent| {
        let pwd = setup_password.get();
        let cpwd = setup_confirm_password.get();
        if cpwd.is_empty() {
            setup_confirm_err.set(Some("請再次輸入密碼".into()));
        } else if pwd != cpwd {
            setup_confirm_err.set(Some("確認密碼與密碼不符".into()));
        } else {
            setup_confirm_err.set(None);
        }
    };

    // Feature: 首次帳號設定
    let do_setup_account = move |_| {
        let ph = setup_phone.get();
        let un = setup_username.get();
        let pwd = setup_password.get();
        let cpwd = setup_confirm_password.get();
        if validate_phone_format(&ph).is_some() { error_msg.set("電話格式不正確".to_string()); return; }
        if validate_account_format(&un).is_some() { error_msg.set("帳號格式不正確".to_string()); return; }
        if let Some(e) = validate_password_format(&pwd) { error_msg.set(e); return; }
        if pwd != cpwd { error_msg.set("確認密碼與密碼不符".to_string()); return; }
        loading.set(true);
        error_msg.set(String::new());
        spawn_local(async move {
            let body = json!({
                "phone": ph,
                "username": un,
                "password": pwd,
                "confirm_password": cpwd
            });
            match api::post::<_, serde_json::Value>("/auth/setup-account", &body).await {
                Ok(resp) => {
                    // Auto-login after setup-account
                    if let Some(token) = resp["sessionToken"].as_str() {
                        let _ = LocalStorage::set("session_token", token.to_string());
                        let cu = crate::CurrentUser {
                            user_id: resp["userId"].as_i64().unwrap_or(0),
                            name: resp["name"].as_str().unwrap_or("").to_string(),
                            role: "Member".to_string(),
                            account: un.clone(),
                            is_first_login: true,
                        };
                        let _ = LocalStorage::set("current_user", serde_json::to_string(&cu).unwrap());
                        user.set(Some(cu));
                        nav_to("/dashboard");
                    } else {
                        success_msg.set("帳號設定成功！請使用帳號登入".to_string());
                        tab.set("login".to_string());
                        loading.set(false);
                    }
                }
                Err(e) => { error_msg.set(e); loading.set(false); }
            }
        });
    };

    view! {
        <div class="login-page">
            <div class="login-box">
                <div class="login-title">"Pet Haven"</div>
                <div class="login-subtitle">"寵物旅宿美容管理系統"</div>
                <div class="login-tabs">
                    <button class=move || format!("login-tab{}", if tab.get() == "login" { " active" } else { "" })
                        on:click=move |_| { tab.set("login".to_string()); error_msg.set(String::new()); success_msg.set(String::new()); }>"登入"</button>
                    <button class=move || format!("login-tab{}", if tab.get() == "register" { " active" } else { "" })
                        on:click=move |_| { tab.set("register".to_string()); error_msg.set(String::new()); success_msg.set(String::new()); }>"會員註冊"</button>
                    <button class=move || format!("login-tab{}", if tab.get() == "forgot" { " active" } else { "" })
                        on:click=move |_| { tab.set("forgot".to_string()); error_msg.set(String::new()); success_msg.set(String::new()); forgot_step.set(1); }>"忘記密碼"</button>
                    <button class=move || format!("login-tab{}", if tab.get() == "setup" { " active" } else { "" })
                        on:click=move |_| { tab.set("setup".to_string()); error_msg.set(String::new()); success_msg.set(String::new()); }>"首次啟用"</button>
                </div>

                {move || if !error_msg.get().is_empty() {
                    view! { <div class="alert alert-error">{error_msg.get()}</div> }.into_any()
                } else { view! { <span></span> }.into_any() }}
                {move || if !success_msg.get().is_empty() {
                    view! { <div class="alert alert-success">{success_msg.get()}</div> }.into_any()
                } else { view! { <span></span> }.into_any() }}

                {move || {
                    let t = tab.get();
                    if t == "register" {
                        view! {
                            <div>
                                <div class="form-group">
                                    <label>"姓名 *"</label>
                                    <input type="text" placeholder="真實姓名"
                                        on:input=move |e| reg_name.set(event_target_value(&e))
                                        on:blur=on_reg_name_blur />
                                    <FieldError err=reg_name_err />
                                </div>
                                <div class="form-group">
                                    <label>"帳號 * (4–20 字元英數字)"</label>
                                    <input type="text" placeholder="登入帳號"
                                        on:input=move |e| reg_account.set(event_target_value(&e))
                                        on:blur=on_reg_account_blur />
                                    <FieldError err=reg_account_err />
                                </div>
                                <div class="form-group">
                                    <label>"密碼 * (至少 8 字元，含大小寫字母與數字)"</label>
                                    <PasswordInput placeholder="密碼"
                                        on_input=Box::new(move |e| reg_password.set(event_target_value(&e)))
                                        on_blur=Box::new(on_reg_password_blur) />
                                    <FieldError err=reg_password_err />
                                </div>
                                <div class="form-group">
                                    <label>"確認密碼 *"</label>
                                    <PasswordInput placeholder="再次輸入密碼"
                                        on_input=Box::new(move |e| reg_confirm_password.set(event_target_value(&e)))
                                        on_blur=Box::new(on_reg_confirm_blur) />
                                    <FieldError err=reg_confirm_err />
                                </div>
                                <div class="form-group">
                                    <label>"電話 * (09xxxxxxxx)"</label>
                                    <input type="tel" placeholder="09xxxxxxxx"
                                        on:input=move |e| reg_phone.set(event_target_value(&e))
                                        on:blur=on_reg_phone_blur />
                                    <FieldError err=reg_phone_err />
                                </div>
                                <button class="btn btn-primary w-full mt-2"
                                    disabled=move || loading.get()
                                    on:click=do_register>
                                    {move || if loading.get() { "處理中..." } else { "立即註冊" }}
                                </button>
                            </div>
                        }.into_any()
                    } else if t == "forgot" {
                        view! {
                            <div>
                                {move || if forgot_step.get() == 1 {
                                    view! {
                                        <div>
                                            <div class="alert alert-info" style="margin-bottom:1rem">
                                                "為保障帳戶安全，請先聯絡櫃檯人員協助確認身份並解鎖重設權限。"
                                                <br/>
                                                "完成確認後，請輸入您綁定的手機號碼，並按下方按鈕進入設置新密碼。"
                                            </div>
                                            <div class="form-group"><label>"手機號碼"</label>
                                                <input type="tel" placeholder="09xxxxxxxx（請輸入綁定手機）"
                                                    on:input=move |e| forgot_phone.set(event_target_value(&e)) /></div>
                                            <button class="btn btn-warning w-full"
                                                disabled=move || loading.get()
                                                on:click=do_forgot_verify>
                                                {move || if loading.get() { "確認中..." } else { "前往設定新密碼" }}
                                            </button>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div>
                                            <div class="alert alert-info" style="margin-bottom:1rem">
                                                "請輸入新密碼完成重設（至少 8 字元，含大小寫字母與數字）。"
                                            </div>
                                            <div class="form-group"><label>"新密碼"</label>
                                                <PasswordInput placeholder="新密碼"
                                                    on_input=Box::new(move |e| reset_new_password.set(event_target_value(&e))) />
                                            </div>
                                            <div class="form-group"><label>"確認新密碼"</label>
                                                <PasswordInput placeholder="再次輸入新密碼"
                                                    on_input=Box::new(move |e| reset_confirm_password.set(event_target_value(&e))) />
                                            </div>
                                            <button class="btn btn-primary w-full"
                                                disabled=move || loading.get()
                                                on:click=do_reset_password>
                                                {move || if loading.get() { "處理中..." } else { "完成密碼重設" }}
                                            </button>
                                            <button class="btn btn-secondary w-full mt-1"
                                                on:click=move |_| { forgot_step.set(1); error_msg.set(String::new()); success_msg.set(String::new()); }>
                                                "← 返回上一步"
                                            </button>
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    } else if t == "setup" {
                        view! {
                            <div>
                                <div class="alert alert-info" style="margin-bottom:1rem">
                                    "由前台人員建立的客戶帳號，請使用門市登記的手機號碼完成首次帳號設定。"
                                </div>
                                <div class="form-group">
                                    <label>"手機號碼 *"</label>
                                    <input type="tel" placeholder="09xxxxxxxx（門市登記）"
                                        on:input=move |e| setup_phone.set(event_target_value(&e))
                                        on:blur=on_setup_phone_blur />
                                    <FieldError err=setup_phone_err />
                                </div>
                                <div class="form-group">
                                    <label>"設定帳號 * (4–20 字元英數字)"</label>
                                    <input type="text" placeholder="登入帳號"
                                        on:input=move |e| setup_username.set(event_target_value(&e))
                                        on:blur=on_setup_username_blur />
                                    <FieldError err=setup_username_err />
                                </div>
                                <div class="form-group">
                                    <label>"設定密碼 * (至少 8 字元，含大小寫字母與數字)"</label>
                                    <PasswordInput placeholder="密碼"
                                        on_input=Box::new(move |e| setup_password.set(event_target_value(&e)))
                                        on_blur=Box::new(on_setup_password_blur) />
                                    <FieldError err=setup_password_err />
                                </div>
                                <div class="form-group">
                                    <label>"確認密碼 *"</label>
                                    <PasswordInput placeholder="再次輸入密碼"
                                        on_input=Box::new(move |e| setup_confirm_password.set(event_target_value(&e)))
                                        on_blur=Box::new(on_setup_confirm_blur) />
                                    <FieldError err=setup_confirm_err />
                                </div>
                                <button class="btn btn-success w-full mt-2"
                                    disabled=move || loading.get()
                                    on:click=do_setup_account>
                                    {move || if loading.get() { "處理中..." } else { "完成帳號設定" }}
                                </button>
                            </div>
                        }.into_any()
                    } else {
                        // login tab (default)
                        view! {
                            <div>
                                <div class="form-group">
                                    <label>"帳號"</label>
                                    <input type="text" placeholder="請輸入帳號"
                                        on:input=move |e| login_account.set(event_target_value(&e))
                                        on:keydown=on_login_keydown />
                                </div>
                                <div class="form-group">
                                    <label>"密碼"</label>
                                    <PasswordInput placeholder="請輸入密碼"
                                        on_input=Box::new(move |e| login_password.set(event_target_value(&e)))
                                        on_keydown=Box::new(on_login_keydown) />
                                </div>
                                <button class="btn btn-primary w-full"
                                    disabled=move || loading.get()
                                    on:click=do_login>
                                    {move || if loading.get() { "登入中..." } else { "登入" }}
                                </button>
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }.into_any()
}
