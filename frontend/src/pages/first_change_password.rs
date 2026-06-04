use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;
use crate::{CurrentUser, api};

fn nav_to(path: &str) {
    let window = web_sys::window().unwrap();
    let _ = window.location().set_href(path);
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
) -> impl IntoView {
    let show = RwSignal::new(false);
    let on_blur_rc: std::rc::Rc<Option<Box<dyn Fn(web_sys::FocusEvent)>>> = std::rc::Rc::new(on_blur);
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
            />
            <button type="button" class="password-toggle" tabindex="-1"
                on:click=move |_| show.update(|v| *v = !*v)>
                {move || if show.get() { "🙈" } else { "👁" }}
            </button>
        </div>
    }
}

/// Feature: 首次改密碼
/// Rule: 新密碼不得與預設密碼相同
/// Rule: 新密碼不得與當前密碼相同
/// Rule: 新密碼須至少 8 字元，含大小寫字母與數字
/// Rule: 確認密碼須與新密碼一致
/// Rule: 成功改密碼後 is_first_login 更新為 false，並導向對應介面
#[component]
pub fn FirstChangePasswordPage(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let new_password = RwSignal::new(String::new());
    let confirm_password = RwSignal::new(String::new());

    let new_password_err: RwSignal<Option<String>> = RwSignal::new(None);
    let confirm_err: RwSignal<Option<String>> = RwSignal::new(None);

    let error_msg = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let submit_attempts = RwSignal::new(0u32);

    // ── blur handlers ───────────────────────────────────────────────────────

    let on_new_password_blur = move |_: web_sys::FocusEvent| {
        new_password_err.set(validate_password_format(&new_password.get()));
    };

    let on_confirm_blur = move |_: web_sys::FocusEvent| {
        let pwd = new_password.get();
        let cpwd = confirm_password.get();
        if cpwd.is_empty() {
            confirm_err.set(Some("請再次輸入新密碼".into()));
        } else if pwd != cpwd {
            confirm_err.set(Some("確認密碼與新密碼不符".into()));
        } else {
            confirm_err.set(None);
        }
    };

    let do_submit = move |_| {
        let np = new_password.get();
        let cp = confirm_password.get();

        // 強制觸發所有欄位驗證
        new_password_err.set(validate_password_format(&np));
        if cp.is_empty() {
            confirm_err.set(Some("請再次輸入新密碼".into()));
        } else if np != cp {
            confirm_err.set(Some("確認密碼與新密碼不符".into()));
        } else {
            confirm_err.set(None);
        }

        let has_inline_err = new_password_err.get().is_some() || confirm_err.get().is_some();
        if has_inline_err {
            let attempts = submit_attempts.get() + 1;
            submit_attempts.set(attempts);
            if attempts >= 2 {
                error_msg.set("請修正以下欄位的錯誤後再送出".to_string());
            }
            return;
        }
        submit_attempts.set(0);

        loading.set(true);
        error_msg.set(String::new());

        spawn_local(async move {
            let body = json!({ "new_password": np, "confirm_password": cp });
            match api::post::<_, serde_json::Value>("/auth/first-change-password", &body).await {
                Ok(resp) => {
                    if let Some(cu) = user.get() {
                        let updated = CurrentUser {
                            user_id: cu.user_id,
                            name: cu.name.clone(),
                            role: cu.role.clone(),
                            account: cu.account.clone(),
                            is_first_login: false,
                        };
                        use gloo_storage::{LocalStorage, Storage};
                        let _ = LocalStorage::set("current_user", serde_json::to_string(&updated).unwrap());
                        user.set(Some(updated));
                    }
                    let redirect = resp.get("redirectTo")
                        .and_then(|r| r.as_str())
                        .unwrap_or("/dashboard");
                    nav_to(if redirect.starts_with('/') { redirect } else { "/dashboard" });
                }
                Err(e) => {
                    // Backend errors like "不得與當前密碼相同" surface as field-level errors
                    let msg = e.clone();
                    if msg.contains("當前密碼") || msg.contains("預設密碼") {
                        new_password_err.set(Some(msg));
                    } else {
                        error_msg.set(msg);
                    }
                    loading.set(false);
                }
            }
        });
    };

    view! {
        <div class="login-page">
            <div class="login-box">
                <div class="login-title">"首次登入 — 請修改密碼"</div>
                <div class="login-subtitle">"為保障帳戶安全，首次登入必須更換密碼"</div>

                {move || if !error_msg.get().is_empty() {
                    view! { <div class="alert alert-error">{error_msg.get()}</div> }.into_any()
                } else { view! { <span></span> }.into_any() }}

                <div class="form-group">
                    <label>"新密碼 * (至少 8 字元，含大小寫字母與數字)"</label>
                    <PasswordInput placeholder="新密碼"
                        on_input=Box::new(move |e| {
                            new_password.set(event_target_value(&e));
                            // 即時清除已通過的錯誤，但不提前報錯（等 blur）
                            if new_password_err.get().is_some()
                                && validate_password_format(&new_password.get()).is_none() {
                                new_password_err.set(None);
                            }
                        })
                        on_blur=Box::new(on_new_password_blur) />
                    <FieldError err=new_password_err />
                </div>
                <div class="form-group">
                    <label>"確認密碼 *"</label>
                    <PasswordInput placeholder="再次輸入新密碼"
                        on_input=Box::new(move |e| {
                            confirm_password.set(event_target_value(&e));
                            // 即時清除已通過的一致性錯誤
                            if confirm_err.get().is_some()
                                && new_password.get() == confirm_password.get() {
                                confirm_err.set(None);
                            }
                        })
                        on_blur=Box::new(on_confirm_blur) />
                    <FieldError err=confirm_err />
                </div>

                <button class="btn btn-primary w-full"
                    disabled=move || loading.get()
                    on:click=do_submit>
                    {move || if loading.get() { "處理中..." } else { "確認變更密碼" }}
                </button>
            </div>
        </div>
    }
}
