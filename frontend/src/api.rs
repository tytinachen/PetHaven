use gloo_net::http::{Request, RequestBuilder};
use gloo_storage::{LocalStorage, SessionStorage, Storage};
use serde::{de::DeserializeOwned, Serialize};
use crate::API_BASE;

fn apply_session(builder: RequestBuilder) -> RequestBuilder {
    if let Ok(token) = LocalStorage::get::<String>("session_token") {
        builder.header("X-Session-Id", &token)
    } else {
        builder
    }
}

/// 從後端錯誤回應抽取人類可讀訊息。
/// 後端錯誤格式為 `{"error":"訊息"}` 或 `{"message":"訊息"}`，這裡會剝掉外層 JSON
/// 包裝，只回傳「訊息」本身，避免把整段 JSON 字串顯示給使用者。
///
/// 若呼叫端不小心把已抽過的訊息 *再* 丟進來，這個函式也能 idempotent 地處理。
pub fn extract_error(text: &str) -> String {
    let trimmed = text.trim();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if let Some(msg) = v.get("message").and_then(|m| m.as_str()) {
            // 容錯：若 message 本身又是一段 JSON，再剝一層
            return extract_error(msg);
        }
        if let Some(err) = v.get("error").and_then(|m| m.as_str()) {
            return extract_error(err);
        }
        // 是 JSON 物件但沒有 error/message 欄位 → fallback 回 trimmed
        return trimmed.to_string();
    }
    trimmed.to_string()
}

/// Called when an authenticated API returns 401 (session expired).
/// Wipes local user state and redirects to home so the UI can't keep pretending
/// the user is logged in.
///
/// Important: this is only invoked for endpoints that REQUIRE an existing
/// session. Pre-auth endpoints (/auth/login, /auth/forgot-password,
/// /auth/setup-account, /auth/reset-password) skip this entirely — a 401 there
/// means "wrong credentials / bad input", which the form should display inline.
fn handle_unauthorized() {
    let _ = LocalStorage::delete("current_user");
    let _ = LocalStorage::delete("session_token");
    SessionStorage::clear();
    if let Some(win) = web_sys::window() {
        let path = win.location().pathname().unwrap_or_default();
        // Never redirect away from the landing or login pages — they don't
        // need a session and the form needs to stay mounted to show errors.
        let on_safe_page = path.is_empty() || path == "/" || path == "/login";
        if !on_safe_page {
            let _ = win.location().set_href("/");
        }
    }
}

/// Endpoints where a 401 means "invalid credentials / input", not "session expired".
/// We must NOT trigger the global session-cleanup / redirect for these.
fn is_preauth_endpoint(path: &str) -> bool {
    path == "/auth/login"
        || path == "/auth/forgot-password"
        || path == "/auth/setup-account"
        || path == "/auth/reset-password"
}

pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let url = format!("{}{}", API_BASE, path);
    let resp = apply_session(Request::get(&url))
        .credentials(web_sys::RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.ok() {
        resp.json::<T>().await.map_err(|e| e.to_string())
    } else {
        if resp.status() == 401 && !is_preauth_endpoint(path) { handle_unauthorized(); }
        let text = resp.text().await.unwrap_or_default();
        Err(extract_error(&text))
    }
}

pub async fn post<B: Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, String> {
    let url = format!("{}{}", API_BASE, path);
    let resp = apply_session(Request::post(&url))
        .credentials(web_sys::RequestCredentials::Include)
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(body).unwrap())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.ok() {
        resp.json::<T>().await.map_err(|e| e.to_string())
    } else {
        if resp.status() == 401 && !is_preauth_endpoint(path) { handle_unauthorized(); }
        let text = resp.text().await.unwrap_or_default();
        Err(extract_error(&text))
    }
}

/// Upload a file as multipart/form-data to POST {path}. Field name is "photo".
pub async fn upload_photo(path: &str, file: web_sys::File) -> Result<String, String> {
    use wasm_bindgen::JsValue;
    use wasm_bindgen::JsCast;

    let form = web_sys::FormData::new().map_err(|e| format!("{:?}", e))?;
    form.append_with_blob_and_filename("photo", &file, &file.name())
        .map_err(|e| format!("{:?}", e))?;

    let url = format!("{}{}", API_BASE, path);

    let mut opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_body(&JsValue::from(form));
    opts.set_credentials(web_sys::RequestCredentials::Include);

    // Add session header
    let headers = web_sys::Headers::new().map_err(|e| format!("{:?}", e))?;
    if let Ok(token) = LocalStorage::get::<String>("session_token") {
        headers.set("X-Session-Id", &token).map_err(|e| format!("{:?}", e))?;
    }
    opts.set_headers(&headers);

    let request = web_sys::Request::new_with_str_and_init(&url, &opts)
        .map_err(|e| format!("{:?}", e))?;

    let window = web_sys::window().ok_or("no window")?;
    let resp_val = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("{:?}", e))?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(|e| format!("{:?}", e))?;

    let text_val = wasm_bindgen_futures::JsFuture::from(
        resp.text().map_err(|e| format!("{:?}", e))?
    ).await.map_err(|e| format!("{:?}", e))?;
    let text = text_val.as_string().unwrap_or_default();

    if resp.ok() {
        // Return the photoUrl from response JSON
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(url) = v["photoUrl"].as_str() {
                return Ok(url.to_string());
            }
        }
        Ok(text)
    } else {
        Err(extract_error(&text))
    }
}

pub async fn put<B: Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, String> {
    let url = format!("{}{}", API_BASE, path);
    let resp = apply_session(Request::put(&url))
        .credentials(web_sys::RequestCredentials::Include)
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(body).unwrap())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.ok() {
        resp.json::<T>().await.map_err(|e| e.to_string())
    } else {
        if resp.status() == 401 && !is_preauth_endpoint(path) { handle_unauthorized(); }
        let text = resp.text().await.unwrap_or_default();
        Err(extract_error(&text))
    }
}
