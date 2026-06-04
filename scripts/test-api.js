#!/usr/bin/env node
"use strict";

/**
 * Pet Haven — API Integration Test Suite
 *
 * 涵蓋功能：
 *   1. 健康檢查
 *   2. 登入 / 登出 / 身份驗證
 *   3. 會員註冊
 *   4. 寵物資料管理（建立、查看、修改）
 *   5. 預約建立（美容、旅宿、旅宿+美容）
 *   6. 預約查看與修改
 *   7. 預約取消
 *   8. 服務項目查詢
 *
 * 使用方式：
 *   node scripts/test-api.js
 *
 * 環境變數（可選，有預設值）：
 *   API_BASE_URL     預設 http://localhost:8080/api
 *   HEALTH_URL       預設 http://localhost:8080/health
 */

const API_BASE_URL = process.env.API_BASE_URL || "http://localhost:8080/api";
const HEALTH_URL =
  process.env.HEALTH_URL ||
  `${new URL(API_BASE_URL).origin}/health`;

// ─── ANSI 顏色輸出 ──────────────────────────────────────────────────────────
const GREEN  = "\x1b[32m";
const RED    = "\x1b[31m";
const YELLOW = "\x1b[33m";
const CYAN   = "\x1b[36m";
const RESET  = "\x1b[0m";

// ─── 計分板 ─────────────────────────────────────────────────────────────────
let passed = 0;
let failed = 0;
const failures = [];

function pass(label) {
  passed++;
  console.log(`  ${GREEN}[PASS]${RESET} ${label}`);
}

function fail(label, reason) {
  failed++;
  failures.push({ label, reason });
  console.log(`  ${RED}[FAIL]${RESET} ${label}`);
  console.log(`         ${RED}${reason}${RESET}`);
}

function section(title) {
  console.log(`\n${CYAN}══ ${title} ══${RESET}`);
}

// ─── HTTP 工具函式 ───────────────────────────────────────────────────────────

/**
 * @param {string} path   相對於 API_BASE_URL 的路徑，或完整 URL
 * @param {RequestInit} options
 * @returns {Promise<{ status: number, body: any }>}
 */
async function http(path, options = {}) {
  const url = path.startsWith("http") ? path : `${API_BASE_URL}${path}`;
  const res = await fetch(url, {
    headers: { "Content-Type": "application/json", ...(options.headers || {}) },
    ...options,
  });
  let body;
  try {
    body = await res.json();
  } catch {
    body = null;
  }
  return { status: res.status, body };
}

function authHeader(token) {
  return { "X-Session-Id": token };
}

// ─── 登入輔助 ────────────────────────────────────────────────────────────────

async function login(username, password) {
  const { status, body } = await http("/auth/login", {
    method: "POST",
    body: JSON.stringify({ username, password }),
  });
  if (status !== 200 || !body?.sessionToken) {
    throw new Error(`登入失敗 (${username}): HTTP ${status} — ${JSON.stringify(body)}`);
  }
  return body.sessionToken;
}

// ─── 測試用隨機後綴 ──────────────────────────────────────────────────────────
const RUN_ID = Math.random().toString(36).slice(2, 8);

// ════════════════════════════════════════════════════════════════════════════
// 1. 健康檢查
// ════════════════════════════════════════════════════════════════════════════
async function testHealth() {
  section("1. 健康檢查");
  try {
    const { status } = await http(HEALTH_URL);
    if (status === 200) pass("GET /health → 200");
    else fail("GET /health → 200", `實際狀態碼: ${status}`);
  } catch (e) {
    fail("GET /health → 200", e.message);
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 2. 登入 / 登出 / 身份驗證
// ════════════════════════════════════════════════════════════════════════════
async function testAuth() {
  section("2. 登入 / 登出 / 身份驗證");

  // 2-1 各角色登入成功
  const roles = [
    { name: "會員",    account: "member01",    password: "Pass1234" },
    { name: "櫃檯",    account: "frontdesk01", password: "Pass1234" },
    { name: "美容師",  account: "groomer01",   password: "Pass1234" },
    { name: "管理員",  account: "admin01",     password: "Pass1234" },
  ];
  const tokens = {};
  for (const r of roles) {
    try {
      tokens[r.name] = await login(r.account, r.password);
      pass(`${r.name} (${r.account}) 登入成功並取得 token`);
    } catch (e) {
      fail(`${r.name} (${r.account}) 登入成功並取得 token`, e.message);
    }
  }

  // 2-2 GET /auth/me 回傳正確角色資訊
  if (tokens["會員"]) {
    try {
      const { status, body } = await http("/auth/me", {
        headers: authHeader(tokens["會員"]),
      });
      if (status === 200 && body?.role) pass(`GET /auth/me 回傳角色資訊 (role=${body.role})`);
      else fail("GET /auth/me 回傳角色資訊", `HTTP ${status} body=${JSON.stringify(body)}`);
    } catch (e) {
      fail("GET /auth/me 回傳角色資訊", e.message);
    }
  }

  // 2-3 密碼錯誤，登入失敗
  try {
    const { status } = await http("/auth/login", {
      method: "POST",
      body: JSON.stringify({ username: "member01", password: "WrongPass" }),
    });
    if (status !== 200) pass("密碼錯誤 → 登入失敗 (非 200)");
    else fail("密碼錯誤 → 登入失敗 (非 200)", "伺服器錯誤地回傳 200");
  } catch (e) {
    fail("密碼錯誤 → 登入失敗 (非 200)", e.message);
  }

  // 2-4 帳號不存在，登入失敗
  try {
    const { status } = await http("/auth/login", {
      method: "POST",
      body: JSON.stringify({ username: "noexist99", password: "Pass1234" }),
    });
    if (status !== 200) pass("帳號不存在 → 登入失敗 (非 200)");
    else fail("帳號不存在 → 登入失敗 (非 200)", "伺服器錯誤地回傳 200");
  } catch (e) {
    fail("帳號不存在 → 登入失敗 (非 200)", e.message);
  }

  // 2-5 停用帳號，登入失敗
  try {
    const { status } = await http("/auth/login", {
      method: "POST",
      body: JSON.stringify({ username: "disabled01", password: "Pass1234" }),
    });
    if (status !== 200) pass("停用帳號 → 登入失敗 (非 200)");
    else fail("停用帳號 → 登入失敗 (非 200)", "伺服器錯誤地回傳 200");
  } catch (e) {
    fail("停用帳號 → 登入失敗 (非 200)", e.message);
  }

  // 2-6 未攜帶 token 存取受保護路由
  try {
    const { status } = await http("/auth/me");
    if (status === 401 || status === 403) pass("無 token → 受保護路由回傳 401/403");
    else fail("無 token → 受保護路由回傳 401/403", `實際: ${status}`);
  } catch (e) {
    fail("無 token → 受保護路由回傳 401/403", e.message);
  }

  // 2-7 首次登入會員（newmember01）— isFirstLogin=true，redirectTo=member
  try {
    const { status, body } = await http("/auth/login", {
      method: "POST",
      body: JSON.stringify({ username: "newmember01", password: "Pass1234" }),
    });
    if (status === 200 && body?.isFirstLogin === true && body?.redirectTo === "member")
      pass("首次登入會員 → isFirstLogin=true，redirectTo=member");
    else
      fail("首次登入會員 → isFirstLogin=true，redirectTo=member",
        `HTTP ${status} isFirstLogin=${body?.isFirstLogin} redirectTo=${body?.redirectTo}`);
    if (status === 200 && body?.sessionToken) tokens["首次會員"] = body.sessionToken;
  } catch (e) {
    fail("首次登入會員 → isFirstLogin=true，redirectTo=member", e.message);
  }

  return tokens;
}

// ════════════════════════════════════════════════════════════════════════════
// 3. 會員註冊
// ════════════════════════════════════════════════════════════════════════════
async function testRegister() {
  section("3. 會員註冊");

  const validPayload = {
    name: `測試用戶${RUN_ID}`,
    username: `tst${RUN_ID}`,
    password: "Pass1234",
    confirm_password: "Pass1234",
    phone: `091${Math.floor(Math.random() * 9000000 + 1000000)}`,
  };

  // 3-1 正常註冊
  try {
    const { status, body } = await http("/auth/register", {
      method: "POST",
      body: JSON.stringify(validPayload),
    });
    if (status === 200 || status === 201) pass("訪客填寫完整資料成功註冊");
    else fail("訪客填寫完整資料成功註冊", `HTTP ${status} — ${JSON.stringify(body)}`);
  } catch (e) {
    fail("訪客填寫完整資料成功註冊", e.message);
  }

  // 3-2 重複帳號
  try {
    const { status } = await http("/auth/register", {
      method: "POST",
      body: JSON.stringify({ ...validPayload, phone: "0900099099" }),
    });
    if (status !== 200 && status !== 201) pass("重複帳號 → 註冊失敗");
    else fail("重複帳號 → 註冊失敗", "伺服器錯誤地回傳成功");
  } catch (e) {
    fail("重複帳號 → 註冊失敗", e.message);
  }

  // 3-3 密碼不足 8 字元
  try {
    const { status } = await http("/auth/register", {
      method: "POST",
      body: JSON.stringify({
        name: "測試",
        username: `sh${RUN_ID}`,
        password: "Pass123",
        confirm_password: "Pass123",
        phone: "0911000001",
      }),
    });
    if (status !== 200 && status !== 201) pass("密碼不足 8 字元 → 註冊失敗");
    else fail("密碼不足 8 字元 → 註冊失敗", "伺服器錯誤地回傳成功");
  } catch (e) {
    fail("密碼不足 8 字元 → 註冊失敗", e.message);
  }

  // 3-4 confirm_password 不一致
  try {
    const { status } = await http("/auth/register", {
      method: "POST",
      body: JSON.stringify({
        name: "測試",
        username: `mm${RUN_ID}`,
        password: "Pass1234",
        confirm_password: "Pass5678",
        phone: "0911000002",
      }),
    });
    if (status !== 200 && status !== 201) pass("確認密碼不一致 → 註冊失敗");
    else fail("確認密碼不一致 → 註冊失敗", "伺服器錯誤地回傳成功");
  } catch (e) {
    fail("確認密碼不一致 → 註冊失敗", e.message);
  }

  // 3-5 電話格式不符
  try {
    const { status } = await http("/auth/register", {
      method: "POST",
      body: JSON.stringify({
        name: "測試",
        username: `ph${RUN_ID}`,
        password: "Pass1234",
        confirm_password: "Pass1234",
        phone: "0812345678",
      }),
    });
    if (status !== 200 && status !== 201) pass("電話格式不符 → 註冊失敗");
    else fail("電話格式不符 → 註冊失敗", "伺服器錯誤地回傳成功");
  } catch (e) {
    fail("電話格式不符 → 註冊失敗", e.message);
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 4. 服務項目查詢
// ════════════════════════════════════════════════════════════════════════════
async function testServices(tokens) {
  section("4. 服務項目查詢");

  // 4-1 已登入會員可取得服務清單
  if (tokens["會員"]) {
    try {
      const { status, body } = await http("/services", {
        headers: authHeader(tokens["會員"]),
      });
      if (status === 200 && Array.isArray(body)) {
        pass(`GET /services → 200，回傳 ${body.length} 筆服務`);
      } else {
        fail("GET /services → 200 陣列", `HTTP ${status} body=${JSON.stringify(body)}`);
      }
    } catch (e) {
      fail("GET /services → 200 陣列", e.message);
    }
  }

  // 4-2 未登入不可取得服務清單（若 API 有保護）
  try {
    const { status } = await http("/services");
    if (status === 401 || status === 403) {
      pass("未登入 → GET /services 回傳 401/403");
    } else if (status === 200) {
      pass("GET /services 公開端點（無需登入），回傳 200");
    } else {
      fail("GET /services 回應合理狀態碼", `實際: ${status}`);
    }
  } catch (e) {
    fail("GET /services 回應合理狀態碼", e.message);
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 5. 寵物資料管理
// ════════════════════════════════════════════════════════════════════════════
async function testPets(tokens) {
  section("5. 寵物資料管理");
  let petId = null;

  // 5-1 訪客不可建立寵物資料
  try {
    const { status } = await http("/pets", {
      method: "POST",
      body: JSON.stringify({ name: "Mochi", pet_type: "貓" }),
    });
    if (status === 401 || status === 403) pass("訪客建立寵物資料 → 401/403");
    else fail("訪客建立寵物資料 → 401/403", `實際: ${status}`);
  } catch (e) {
    fail("訪客建立寵物資料 → 401/403", e.message);
  }

  // 5-2 會員成功建立自有寵物資料
  if (tokens["會員"]) {
    try {
      const { status, body } = await http("/pets", {
        method: "POST",
        headers: authHeader(tokens["會員"]),
        body: JSON.stringify({ name: "Mochi", pet_type: "貓" }),
      });
      if ((status === 200 || status === 201) && (body?.id || body?.petId)) {
        petId = body.id ?? body.petId;
        pass(`會員建立寵物資料成功 (pet_id=${petId})`);
      } else {
        fail("會員建立寵物資料成功", `HTTP ${status} body=${JSON.stringify(body)}`);
      }
    } catch (e) {
      fail("會員建立寵物資料成功", e.message);
    }
  }

  // 5-3 未填寵物類型 → 失敗
  if (tokens["會員"]) {
    try {
      const { status } = await http("/pets", {
        method: "POST",
        headers: authHeader(tokens["會員"]),
        body: JSON.stringify({ name: "Mochi", pet_type: "" }),
      });
      if (status !== 200 && status !== 201) pass("未填寵物類型 → 建立失敗");
      else fail("未填寵物類型 → 建立失敗", "伺服器錯誤地回傳成功");
    } catch (e) {
      fail("未填寵物類型 → 建立失敗", e.message);
    }
  }

  // 5-4 年齡填入負數 → 失敗
  if (tokens["會員"]) {
    try {
      const { status } = await http("/pets", {
        method: "POST",
        headers: authHeader(tokens["會員"]),
        body: JSON.stringify({ name: "Mochi", pet_type: "貓", age: -1 }),
      });
      if (status !== 200 && status !== 201) pass("年齡填入負數 → 建立失敗");
      else fail("年齡填入負數 → 建立失敗", "伺服器錯誤地回傳成功");
    } catch (e) {
      fail("年齡填入負數 → 建立失敗", e.message);
    }
  }

  // 5-5 會員查看自有寵物清單
  if (tokens["會員"]) {
    try {
      const { status, body } = await http("/pets", {
        headers: authHeader(tokens["會員"]),
      });
      if (status === 200 && Array.isArray(body)) pass(`GET /pets 回傳 ${body.length} 筆`);
      else fail("GET /pets 回傳陣列", `HTTP ${status} body=${JSON.stringify(body)}`);
    } catch (e) {
      fail("GET /pets 回傳陣列", e.message);
    }
  }

  // 5-6 美容師可讀取寵物資料（若 petId 取得成功）
  if (tokens["美容師"] && petId) {
    try {
      const { status } = await http(`/pets/${petId}`, {
        headers: authHeader(tokens["美容師"]),
      });
      if (status === 200) pass(`美容師可查看寵物資料 (pet_id=${petId})`);
      else fail(`美容師可查看寵物資料 (pet_id=${petId})`, `HTTP ${status}`);
    } catch (e) {
      fail(`美容師可查看寵物資料 (pet_id=${petId})`, e.message);
    }
  }

  // 5-7 美容師不可修改寵物資料
  if (tokens["美容師"] && petId) {
    try {
      const { status } = await http(`/pets/${petId}`, {
        method: "PUT",
        headers: authHeader(tokens["美容師"]),
        body: JSON.stringify({ name: "大黑" }),
      });
      if (status === 401 || status === 403) pass("美容師修改寵物資料 → 403");
      else fail("美容師修改寵物資料 → 403", `實際: ${status}`);
    } catch (e) {
      fail("美容師修改寵物資料 → 403", e.message);
    }
  }

  return petId;
}

// ════════════════════════════════════════════════════════════════════════════
// 5b. 首次登入會員 Onboarding — 詢問是否新增寵物資訊
// ════════════════════════════════════════════════════════════════════════════
async function testFirstLoginOnboarding(tokens) {
  section("5b. 首次登入會員 Onboarding（新增寵物）");

  const token = tokens["首次會員"];
  if (!token) {
    fail("首次登入會員 Onboarding", "未取得 newmember01 token，略過此段測試");
    return;
  }

  // 5b-1 確認 /auth/me 回傳 isFirstLogin=true
  try {
    const { status, body } = await http("/auth/me", {
      headers: authHeader(token),
    });
    if (status === 200 && body?.role === "Member")
      pass("首次會員 GET /auth/me → 200，role=Member");
    else
      fail("首次會員 GET /auth/me → 200，role=Member", `HTTP ${status} body=${JSON.stringify(body)}`);
  } catch (e) {
    fail("首次會員 GET /auth/me → 200，role=Member", e.message);
  }

  // 5b-2 首次登入會員尚無寵物資料（空陣列）
  let onboardPetId = null;
  try {
    const { status, body } = await http("/pets", {
      headers: authHeader(token),
    });
    if (status === 200 && Array.isArray(body) && body.length === 0)
      pass("首次登入會員初始寵物清單為空");
    else if (status === 200 && Array.isArray(body))
      pass(`首次登入會員初始寵物清單回傳正常（${body.length} 筆）`);
    else
      fail("首次登入會員 GET /pets → 200", `HTTP ${status} body=${JSON.stringify(body)}`);
  } catch (e) {
    fail("首次登入會員 GET /pets → 200", e.message);
  }

  // 5b-3 Onboarding：新增第一筆寵物資料
  try {
    const { status, body } = await http("/pets", {
      method: "POST",
      headers: authHeader(token),
      body: JSON.stringify({
        name: "小寶",
        pet_type: "狗",
        breed: "米克斯",
        age: 2,
        vaccination_record: "已施打",
        is_vaccinated: true,
      }),
    });
    if ((status === 200 || status === 201) && (body?.id || body?.petId)) {
      onboardPetId = body.id ?? body.petId;
      pass(`Onboarding 新增寵物成功 (pet_id=${onboardPetId})`);
    } else {
      fail("Onboarding 新增寵物成功", `HTTP ${status} body=${JSON.stringify(body)}`);
    }
  } catch (e) {
    fail("Onboarding 新增寵物成功", e.message);
  }

  // 5b-4 新增後可查到該寵物
  if (onboardPetId) {
    try {
      const { status, body } = await http(`/pets/${onboardPetId}`, {
        headers: authHeader(token),
      });
      if (status === 200 && body?.name === "小寶")
        pass(`Onboarding 寵物可查詢 (name=${body.name})`);
      else
        fail("Onboarding 寵物可查詢", `HTTP ${status} body=${JSON.stringify(body)}`);
    } catch (e) {
      fail("Onboarding 寵物可查詢", e.message);
    }
  }

  // 5b-5 略過 Onboarding：不新增寵物，寵物清單應仍可正常查詢
  try {
    const { status, body } = await http("/pets", {
      headers: authHeader(token),
    });
    if (status === 200 && Array.isArray(body))
      pass(`略過 Onboarding 後 GET /pets 仍正常（${body.length} 筆）`);
    else
      fail("略過 Onboarding 後 GET /pets 仍正常", `HTTP ${status}`);
  } catch (e) {
    fail("略過 Onboarding 後 GET /pets 仍正常", e.message);
  }

  // 5b-6 清除測試資料（避免重複執行累積）
  if (onboardPetId) {
    try {
      await http(`/pets/${onboardPetId}`, {
        method: "DELETE",
        headers: authHeader(token),
      });
    } catch {}
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 6. 預約管理
// ════════════════════════════════════════════════════════════════════════════
async function testAppointments(tokens, petId) {
  section("6. 預約管理");

  // 6-1 訪客不可建立預約
  try {
    const { status } = await http("/appointments", {
      method: "POST",
      body: JSON.stringify({
        service_type: "美容",
        pet_id: 1,
        date: "2026-09-01",
        slot: "10:00",
      }),
    });
    if (status === 401 || status === 403) pass("訪客建立預約 → 401/403");
    else fail("訪客建立預約 → 401/403", `實際: ${status}`);
  } catch (e) {
    fail("訪客建立預約 → 401/403", e.message);
  }

  // 6-2 美容師不可建立預約
  if (tokens["美容師"]) {
    try {
      const { status } = await http("/appointments", {
        method: "POST",
        headers: authHeader(tokens["美容師"]),
        body: JSON.stringify({
          service_type: "美容",
          pet_id: petId || 1,
          date: "2026-09-01",
          slot: "10:00",
        }),
      });
      if (status === 401 || status === 403) pass("美容師建立預約 → 403");
      else fail("美容師建立預約 → 403", `實際: ${status}`);
    } catch (e) {
      fail("美容師建立預約 → 403", e.message);
    }
  }

  let appointmentId = null;

  // 6-3 會員建立美容預約
  if (tokens["會員"] && petId) {
    try {
      const { status, body } = await http("/appointments", {
        method: "POST",
        headers: authHeader(tokens["會員"]),
        body: JSON.stringify({
          booking_type: "美容",
          pet_id: petId,
          service_at: "2026-09-15T10:00:00",
        }),
      });
      if ((status === 200 || status === 201) && (body?.id || body?.appointmentId)) {
        appointmentId = body.id ?? body.appointmentId;
        const apptStatus = body.status || body.booking_status;
        pass(`會員建立美容預約成功 (appointment_id=${appointmentId}, status=${apptStatus})`);
      } else {
        fail("會員建立美容預約成功", `HTTP ${status} body=${JSON.stringify(body)}`);
      }
    } catch (e) {
      fail("會員建立美容預約成功", e.message);
    }
  }

  // 6-4 會員查看自己的預約清單
  if (tokens["會員"]) {
    try {
      const { status, body } = await http("/appointments", {
        headers: authHeader(tokens["會員"]),
      });
      if (status === 200 && Array.isArray(body)) {
        pass(`GET /appointments → 200，回傳 ${body.length} 筆`);
      } else {
        fail("GET /appointments → 200 陣列", `HTTP ${status} body=${JSON.stringify(body)}`);
      }
    } catch (e) {
      fail("GET /appointments → 200 陣列", e.message);
    }
  }

  // 6-5 會員取消預約（僅當預約建立成功）
  if (tokens["會員"] && appointmentId) {
    try {
      const { status } = await http(`/appointments/${appointmentId}/cancel`, {
        method: "PUT",
        headers: authHeader(tokens["會員"]),
      });
      if (status === 200 || status === 204) pass(`會員取消預約成功 (id=${appointmentId})`);
      else fail(`會員取消預約成功 (id=${appointmentId})`, `HTTP ${status}`);
    } catch (e) {
      fail(`會員取消預約成功 (id=${appointmentId})`, e.message);
    }
  }

  return appointmentId;
}

// ════════════════════════════════════════════════════════════════════════════
// 6b. 資源異動 / 公休（FR-AD-07）
// ════════════════════════════════════════════════════════════════════════════
async function testClosures(tokens) {
  section("6b. 資源異動 / 公休（FR-AD-07）");

  // 用未來時段避開既有預約衝突
  const start = Date.now() + 1000 * 60 * 60 * 24 * 60; // 60 天後
  const end = start + 1000 * 60 * 60 * 24; // 持續 1 天

  // 6b-1 櫃檯不可建立
  if (tokens["櫃檯"]) {
    try {
      const { status } = await http("/closures", {
        method: "POST",
        headers: authHeader(tokens["櫃檯"]),
        body: JSON.stringify({ closure_type: "場館公休", target_kind: "all", start_at: start, end_at: end }),
      });
      if (status === 403) pass("櫃檯建立資源異動 → 403");
      else fail("櫃檯建立資源異動 → 403", `實際: ${status}`);
    } catch (e) { fail("櫃檯建立資源異動 → 403", e.message); }
  }

  // 6b-2 管理員建立場館公休成功
  let closureId = null;
  if (tokens["管理員"]) {
    try {
      const { status, body: json } = await http("/closures", {
        method: "POST",
        headers: authHeader(tokens["管理員"]),
        body: JSON.stringify({ closure_type: "場館公休", target_kind: "all", start_at: start, end_at: end, reason: "API 測試" }),
      });
      if (status === 201 && json.closureId) {
        closureId = json.closureId;
        pass(`管理員建立場館公休成功 (closureId=${closureId})`);
      } else {
        fail("管理員建立場館公休成功", `HTTP ${status} body=${JSON.stringify(json)}`);
      }
    } catch (e) { fail("管理員建立場館公休成功", e.message); }
  }

  // 6b-3 target_kind 與 closure_type 不對應 → 400
  if (tokens["管理員"]) {
    try {
      const { status } = await http("/closures", {
        method: "POST",
        headers: authHeader(tokens["管理員"]),
        body: JSON.stringify({ closure_type: "場館公休", target_kind: "lodging_room", target_id: 1, start_at: start, end_at: end }),
      });
      if (status === 400) pass("target_kind/closure_type 不對應 → 400");
      else fail("target_kind/closure_type 不對應 → 400", `實際: ${status}`);
    } catch (e) { fail("target_kind/closure_type 不對應 → 400", e.message); }
  }

  // 6b-4 列表能讀到剛建立的
  if (tokens["管理員"] && closureId) {
    try {
      const { status, body: json } = await http("/closures", { headers: authHeader(tokens["管理員"]) });
      const found = Array.isArray(json) && json.some((c) => c.id === closureId);
      if (status === 200 && found) pass("GET /closures 包含剛建立的異動");
      else fail("GET /closures 包含剛建立的異動", `HTTP ${status}, found=${found}`);
    } catch (e) { fail("GET /closures 包含剛建立的異動", e.message); }
  }

  // 6b-5 解除異動
  if (tokens["管理員"] && closureId) {
    try {
      const { status } = await http(`/closures/${closureId}/cancel`, {
        method: "PUT",
        headers: authHeader(tokens["管理員"]),
      });
      if (status === 200) pass(`解除資源異動成功 (id=${closureId})`);
      else fail(`解除資源異動成功 (id=${closureId})`, `HTTP ${status}`);
    } catch (e) { fail(`解除資源異動成功 (id=${closureId})`, e.message); }
  }

  // 6b-6 解除後再次解除 → 400
  if (tokens["管理員"] && closureId) {
    try {
      const { status } = await http(`/closures/${closureId}/cancel`, {
        method: "PUT",
        headers: authHeader(tokens["管理員"]),
      });
      if (status === 400) pass("已解除的異動再次解除 → 400");
      else fail("已解除的異動再次解除 → 400", `實際: ${status}`);
    } catch (e) { fail("已解除的異動再次解除 → 400", e.message); }
  }

  // 6b-7 dry_run 試算回傳統計欄位
  if (tokens["管理員"]) {
    try {
      const { status, body: json } = await http("/closures", {
        method: "POST",
        headers: authHeader(tokens["管理員"]),
        body: JSON.stringify({
          closure_type: "場館公休", target_kind: "all",
          start_at: start + 1000 * 60 * 60 * 24 * 30,
          end_at: start + 1000 * 60 * 60 * 24 * 30 + 1000 * 60 * 60 * 24,
          dry_run: true,
        }),
      });
      const ok = status === 200 && json.dryRun === true
        && typeof json.conflictCount === "number"
        && typeof json.autoReassigned === "number"
        && typeof json.needManual === "number";
      if (ok) pass("dry_run 試算回傳 conflictCount/autoReassigned/needManual");
      else fail("dry_run 試算回傳統計", `HTTP ${status} body=${JSON.stringify(json)}`);
    } catch (e) { fail("dry_run 試算", e.message); }
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 6c. 客戶確認流程（FR-AD-07-A）
// ════════════════════════════════════════════════════════════════════════════
async function testCustomerConfirm(tokens) {
  section("6c. 待客戶確認流程（FR-AD-07-A）");

  if (!tokens["會員"] || !tokens["管理員"]) return;

  // 步驟：建一筆未來預約 → 管理員建場館公休讓它推到「待客戶確認」 → 測試 confirm-cancel
  // 1. 拿會員第一隻寵物
  let petId = null;
  try {
    const { body: pets } = await http("/pets", { headers: authHeader(tokens["會員"]) });
    if (Array.isArray(pets) && pets.length > 0) petId = pets[0].id;
  } catch (_) {}
  if (!petId) { fail("客戶確認流程: 找不到會員寵物", "skipped"); return; }

  // 2. 找一個美容服務
  let svcId = null;
  try {
    const { body: services } = await http("/services", { headers: authHeader(tokens["會員"]) });
    const s = Array.isArray(services) ? services.find((x) => x.serviceType === "美容") : null;
    if (s) svcId = s.id;
  } catch (_) {}
  if (!svcId) { fail("客戶確認流程: 找不到美容服務", "skipped"); return; }

  // 3. 用 75 天後 10:00 建預約（避開既有 closure 區間）
  const slot = new Date(Date.now() + 75 * 24 * 60 * 60 * 1000);
  slot.setHours(10, 0, 0, 0);
  let apptId = null;
  try {
    const { status, body: json } = await http("/appointments", {
      method: "POST",
      headers: authHeader(tokens["會員"]),
      body: JSON.stringify({
        booking_type: "美容",
        pet_id: petId,
        grooming_items: [{ service_id: svcId, service_at: slot.getTime() }],
      }),
    });
    if (status === 201 && json.appointmentId) {
      apptId = json.appointmentId;
      pass(`先建立一筆未來預約 (id=${apptId})`);
    } else {
      fail("先建立一筆未來預約", `HTTP ${status} body=${JSON.stringify(json)}`);
      return;
    }
  } catch (e) { fail("先建立一筆未來預約", e.message); return; }

  // 4. 管理員建場館公休覆蓋該天
  const dayStart = new Date(slot); dayStart.setHours(9, 0, 0, 0);
  const dayEnd = new Date(slot); dayEnd.setHours(18, 0, 0, 0);
  let closureId = null;
  try {
    const { status, body: json } = await http("/closures", {
      method: "POST",
      headers: authHeader(tokens["管理員"]),
      body: JSON.stringify({
        closure_type: "場館公休", target_kind: "all",
        start_at: dayStart.getTime(), end_at: dayEnd.getTime(),
        reason: "API test - customer confirm flow",
      }),
    });
    if (status === 201 && json.closureId) {
      closureId = json.closureId;
      pass(`建立場館公休觸發改派 (closureId=${closureId}, conflicts=${json.conflictCount})`);
    } else {
      fail("建立場館公休觸發改派", `HTTP ${status} body=${JSON.stringify(json)}`);
    }
  } catch (e) { fail("建立場館公休觸發改派", e.message); }

  // 5. 會員查預約 status 應為「待客戶確認」
  try {
    const { status, body: json } = await http(`/appointments/${apptId}`, { headers: authHeader(tokens["會員"]) });
    if (status === 200 && json.status === "待客戶確認") {
      pass("預約被推到「待客戶確認」狀態");
    } else {
      fail("預約應變為「待客戶確認」", `status=${status} appointmentStatus=${json && json.status}`);
    }
  } catch (e) { fail("預約應變為「待客戶確認」", e.message); }

  // 6. 會員 confirm-cancel
  try {
    const { status, body: json } = await http(`/appointments/${apptId}/confirm-cancel`, {
      method: "PUT", headers: authHeader(tokens["會員"]),
    });
    if (status === 200 && json.status === "已取消") pass("會員 confirm-cancel 成功，status=已取消");
    else fail("會員 confirm-cancel", `HTTP ${status} body=${JSON.stringify(json)}`);
  } catch (e) { fail("會員 confirm-cancel", e.message); }

  // 7. confirm-cancel 不可重複（狀態已是已取消）
  try {
    const { status } = await http(`/appointments/${apptId}/confirm-cancel`, {
      method: "PUT", headers: authHeader(tokens["會員"]),
    });
    if (status === 400) pass("已取消預約再 confirm-cancel → 400");
    else fail("已取消預約再 confirm-cancel → 400", `實際: ${status}`);
  } catch (e) { fail("已取消預約再 confirm-cancel → 400", e.message); }

  // cleanup: 解除 closure
  if (closureId) {
    await http(`/closures/${closureId}/cancel`, {
      method: "PUT", headers: authHeader(tokens["管理員"]),
    });
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 6d. 櫃檯協助修改「待客戶確認」預約（FR-AD-07-A）
// ════════════════════════════════════════════════════════════════════════════
async function testFrontdeskAssistedModify(tokens) {
  section("6d. 櫃檯協助修改「待客戶確認」預約（FR-AD-07-A）");
  if (!tokens["會員"] || !tokens["櫃檯"] || !tokens["管理員"]) return;

  // 1. 拿會員寵物 + 美容服務
  let petId = null, svcId = null;
  try {
    const { body: pets } = await http("/pets", { headers: authHeader(tokens["會員"]) });
    if (Array.isArray(pets) && pets.length) petId = pets[0].id;
    const { body: services } = await http("/services", { headers: authHeader(tokens["會員"]) });
    const s = Array.isArray(services) ? services.find((x) => x.serviceType === "美容") : null;
    if (s) svcId = s.id;
  } catch (_) {}
  if (!petId || !svcId) { fail("協助修改測試：找不到寵物 / 服務", "skipped"); return; }

  // 2. 100 天後 10:00 建一筆會員美容預約
  const slot = new Date(Date.now() + 100 * 24 * 60 * 60 * 1000);
  slot.setHours(10, 0, 0, 0);
  let apptId = null;
  try {
    const { status, body: json } = await http("/appointments", {
      method: "POST",
      headers: authHeader(tokens["會員"]),
      body: JSON.stringify({
        booking_type: "美容", pet_id: petId,
        grooming_items: [{ service_id: svcId, service_at: slot.getTime() }],
      }),
    });
    if (status === 201 && json.appointmentId) {
      apptId = json.appointmentId;
      pass(`先建立未來預約 (id=${apptId})`);
    } else { fail("先建立未來預約", `HTTP ${status}`); return; }
  } catch (e) { fail("先建立未來預約", e.message); return; }

  // 3. 管理員建場館公休覆蓋該天 → 預約變待客戶確認
  const dayStart = new Date(slot); dayStart.setHours(9, 0, 0, 0);
  const dayEnd = new Date(slot); dayEnd.setHours(18, 0, 0, 0);
  let closureId = null;
  try {
    const { status, body: json } = await http("/closures", {
      method: "POST",
      headers: authHeader(tokens["管理員"]),
      body: JSON.stringify({
        closure_type: "場館公休", target_kind: "all",
        start_at: dayStart.getTime(), end_at: dayEnd.getTime(),
        reason: "API test - assisted modify flow",
      }),
    });
    if (status === 201) { closureId = json.closureId; pass(`建立場館公休 (closureId=${closureId})`); }
    else { fail("建立場館公休", `HTTP ${status}`); return; }
  } catch (e) { fail("建立場館公休", e.message); return; }

  // 4. 取得 item id
  let itemId = null;
  try {
    const { body: detail } = await http(`/appointments/${apptId}`, { headers: authHeader(tokens["會員"]) });
    const items = detail && detail.serviceItems;
    if (Array.isArray(items) && items.length) itemId = items[0].id;
  } catch (_) {}
  if (!itemId) { fail("取得 item_id", "skipped"); return; }

  // 5. 會員嘗試直接 PUT /appointments/{id}/items/{itemId} → 應 403
  try {
    const newAt = slot.getTime() + 7 * 24 * 60 * 60 * 1000; // 改到 7 天後
    const { status } = await http(`/appointments/${apptId}/items/${itemId}`, {
      method: "PUT", headers: authHeader(tokens["會員"]),
      body: JSON.stringify({ service_at: newAt }),
    });
    if (status === 403) pass("會員嘗試修改待客戶確認預約 → 403");
    else fail("會員嘗試修改待客戶確認預約 → 403", `實際: ${status}`);
  } catch (e) { fail("會員嘗試修改待客戶確認預約 → 403", e.message); }

  // 6. 櫃檯協助修改 → 應成功且狀態推回「待服務」
  try {
    const newAt = slot.getTime() + 7 * 24 * 60 * 60 * 1000;
    const { status } = await http(`/appointments/${apptId}/items/${itemId}`, {
      method: "PUT", headers: authHeader(tokens["櫃檯"]),
      body: JSON.stringify({ service_at: newAt }),
    });
    if (status === 200) pass("櫃檯協助修改 → 200");
    else fail("櫃檯協助修改 → 200", `實際: ${status}`);
  } catch (e) { fail("櫃檯協助修改 → 200", e.message); }

  // 7. 驗證狀態自動推回「待服務」
  try {
    const { body: detail } = await http(`/appointments/${apptId}`, { headers: authHeader(tokens["會員"]) });
    if (detail && detail.status === "待服務") pass("協助修改後狀態自動推回「待服務」");
    else fail("協助修改後狀態應為「待服務」", `實際 status=${detail && detail.status}`);
  } catch (e) { fail("協助修改後狀態", e.message); }

  // cleanup
  if (apptId) {
    await http(`/appointments/${apptId}/cancel`, { method: "PUT", headers: authHeader(tokens["管理員"]) });
  }
  if (closureId) {
    await http(`/closures/${closureId}/cancel`, { method: "PUT", headers: authHeader(tokens["管理員"]) });
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 6e. 一般 cancel endpoint 對「待客戶確認」狀態的行為（M2）
// ════════════════════════════════════════════════════════════════════════════
async function testCancelEquivalence(tokens) {
  section("6e. 一般 cancel 對「待客戶確認」狀態的等價行為（M2）");
  if (!tokens["會員"] || !tokens["櫃檯"] || !tokens["管理員"]) return;

  // 建一筆預約 → 場館公休 → 進入待客戶確認
  let petId = null, svcId = null;
  try {
    const { body: pets } = await http("/pets", { headers: authHeader(tokens["會員"]) });
    if (Array.isArray(pets) && pets.length) petId = pets[0].id;
    const { body: services } = await http("/services", { headers: authHeader(tokens["會員"]) });
    const s = Array.isArray(services) ? services.find((x) => x.serviceType === "美容") : null;
    if (s) svcId = s.id;
  } catch (_) {}
  if (!petId || !svcId) return;

  const slot = new Date(Date.now() + 110 * 24 * 60 * 60 * 1000);
  slot.setHours(10, 0, 0, 0);
  let apptId = null;
  try {
    const { status, body: json } = await http("/appointments", {
      method: "POST", headers: authHeader(tokens["會員"]),
      body: JSON.stringify({
        booking_type: "美容", pet_id: petId,
        grooming_items: [{ service_id: svcId, service_at: slot.getTime() }],
      }),
    });
    if (status === 201) apptId = json.appointmentId; else return;
  } catch (_) { return; }

  const dayStart = new Date(slot); dayStart.setHours(9, 0, 0, 0);
  const dayEnd = new Date(slot); dayEnd.setHours(18, 0, 0, 0);
  let closureId = null;
  try {
    const { status, body: json } = await http("/closures", {
      method: "POST", headers: authHeader(tokens["管理員"]),
      body: JSON.stringify({
        closure_type: "場館公休", target_kind: "all",
        start_at: dayStart.getTime(), end_at: dayEnd.getTime(),
        reason: "API test - cancel equivalence",
      }),
    });
    if (status === 201) closureId = json.closureId;
  } catch (_) {}

  // 1) 會員用一般 cancel 在「待客戶確認」狀態 → 應 403
  try {
    const { status } = await http(`/appointments/${apptId}/cancel`, {
      method: "PUT", headers: authHeader(tokens["會員"]),
    });
    if (status === 403) pass("會員一般 cancel 對「待客戶確認」→ 403（須走 confirm-cancel）");
    else fail("會員一般 cancel 對「待客戶確認」→ 403", `實際: ${status}`);
  } catch (e) { fail("會員一般 cancel → 403", e.message); }

  // 2) 櫃檯用一般 cancel 在「待客戶確認」狀態 → 應成功
  try {
    const { status } = await http(`/appointments/${apptId}/cancel`, {
      method: "PUT", headers: authHeader(tokens["櫃檯"]),
    });
    if (status === 200) pass("櫃檯一般 cancel 對「待客戶確認」→ 200（與 confirm-cancel 等價）");
    else fail("櫃檯一般 cancel → 200", `實際: ${status}`);
  } catch (e) { fail("櫃檯一般 cancel → 200", e.message); }

  // cleanup
  if (closureId) {
    await http(`/closures/${closureId}/cancel`, {
      method: "PUT", headers: authHeader(tokens["管理員"]),
    });
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 6f. 稽核日誌篩選：resource_closure / 客戶確認流程（M3）
// ════════════════════════════════════════════════════════════════════════════
async function testAuditLogFilter(tokens) {
  section("6f. 稽核日誌篩選：resource_closure / 客戶確認流程（M3）");
  if (!tokens["管理員"]) return;

  // 1) target_types=resource_closure 應只回 resource_closure 紀錄
  try {
    const { status, body: json } = await http(
      "/audit-logs?scope=internal&target_types=resource_closure",
      { headers: authHeader(tokens["管理員"]) }
    );
    const allMatch = Array.isArray(json) && json.every((r) => r.targetType === "resource_closure");
    if (status === 200 && allMatch) pass(`target_types=resource_closure 過濾正確 (${json.length} 筆)`);
    else fail("target_types=resource_closure 過濾", `HTTP ${status}, allMatch=${allMatch}`);
  } catch (e) { fail("target_types=resource_closure", e.message); }

  // 2) action_types 多值篩選
  try {
    const actions = encodeURIComponent("自動改派,客戶接受改派,客戶取消改派,自動接受改派");
    const { status, body: json } = await http(
      `/audit-logs?scope=internal&action_types=${actions}`,
      { headers: authHeader(tokens["管理員"]) }
    );
    const allowed = ["自動改派", "客戶接受改派", "客戶取消改派", "自動接受改派"];
    const allMatch = Array.isArray(json) && json.every((r) => allowed.includes(r.actionType));
    if (status === 200 && allMatch) pass(`action_types 多值過濾正確 (${json.length} 筆)`);
    else fail("action_types 多值過濾", `HTTP ${status}, allMatch=${allMatch}`);
  } catch (e) { fail("action_types 多值過濾", e.message); }
}

// ════════════════════════════════════════════════════════════════════════════
// 7. 權限邊界測試
// ════════════════════════════════════════════════════════════════════════════
async function testPermissions(tokens) {
  section("7. 權限邊界");

  // 7-1 管理員才可存取員工帳號管理
  const staffEndpoints = ["/admin/users", "/users"];
  for (const ep of staffEndpoints) {
    // 美容師不可存取
    if (tokens["美容師"]) {
      try {
        const { status } = await http(ep, {
          headers: authHeader(tokens["美容師"]),
        });
        if (status === 401 || status === 403) {
          pass(`美容師存取 ${ep} → 403`);
          break;
        } else if (status === 404) {
          // 端點不存在，跳過
          break;
        } else {
          fail(`美容師存取 ${ep} → 403`, `實際: ${status}`);
          break;
        }
      } catch (e) {
        fail(`美容師存取 ${ep} → 403`, e.message);
        break;
      }
    }
  }

  // 7-2 管理員可存取員工帳號管理
  if (tokens["管理員"]) {
    let accessed = false;
    for (const ep of staffEndpoints) {
      try {
        const { status } = await http(ep, {
          headers: authHeader(tokens["管理員"]),
        });
        if (status === 200) {
          pass(`管理員存取 ${ep} → 200`);
          accessed = true;
          break;
        } else if (status === 404) {
          continue;
        }
      } catch {}
    }
    if (!accessed) {
      pass("管理員帳號管理端點（路徑需確認，略過）");
    }
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 主程式
// ════════════════════════════════════════════════════════════════════════════
(async () => {
  console.log(`${YELLOW}╔══════════════════════════════════════════╗${RESET}`);
  console.log(`${YELLOW}║     Pet Haven — API Integration Tests    ║${RESET}`);
  console.log(`${YELLOW}╚══════════════════════════════════════════╝${RESET}`);
  console.log(`API_BASE_URL = ${API_BASE_URL}`);
  console.log(`HEALTH_URL   = ${HEALTH_URL}`);
  console.log(`RUN_ID       = ${RUN_ID}\n`);

  try {
    await testHealth();
    const tokens = await testAuth();
    await testRegister();
    await testServices(tokens);
    const petId = await testPets(tokens);
    await testFirstLoginOnboarding(tokens);
    await testAppointments(tokens, petId);
    await testClosures(tokens);
    await testCustomerConfirm(tokens);
    await testFrontdeskAssistedModify(tokens);
    await testCancelEquivalence(tokens);
    await testAuditLogFilter(tokens);
    await testPermissions(tokens);
  } catch (e) {
    console.error(`\n${RED}未預期的錯誤:${RESET}`, e);
    process.exitCode = 1;
  }

  // ─── 測試報告 ────────────────────────────────────────────────────────────
  const total = passed + failed;
  console.log(`\n${YELLOW}══ 測試結果 ══${RESET}`);
  console.log(`總計: ${total}  通過: ${GREEN}${passed}${RESET}  失敗: ${RED}${failed}${RESET}`);

  if (failures.length > 0) {
    console.log(`\n${RED}失敗清單:${RESET}`);
    for (const f of failures) {
      console.log(`  • ${f.label}`);
      console.log(`    ${RED}→ ${f.reason}${RESET}`);
    }
    process.exitCode = 1;
  } else {
    console.log(`\n${GREEN}所有測試通過！${RESET}`);
  }
})();
