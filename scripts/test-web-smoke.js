#!/usr/bin/env node
"use strict";

let chromium;
let request;

try {
  ({ chromium, request } = require("playwright"));
} catch (err) {
  console.error("Missing dependency: playwright");
  console.error("Install it first with: npm install --save-dev playwright");
  process.exit(1);
}

const FRONTEND_URL = process.env.FRONTEND_URL || "http://localhost:5173";
const API_BASE_URL = process.env.API_BASE_URL || "http://localhost:8080/api";
const HEALTH_URL = process.env.HEALTH_URL || `${new URL(API_BASE_URL).origin}/health`;
const HEADLESS = process.env.HEADLESS
  ? !(process.env.HEADLESS === "false" || process.env.HEADLESS === "0")
  : false;
const SLOW_MO = Number(process.env.SLOW_MO || 0);

const USERS = [
  {
    name: "member",
    account: process.env.MEMBER_ACCOUNT || "member01",
    password: process.env.MEMBER_PASSWORD || "Pass1234",
    expectedSidebarItems: 8,
  },
  {
    name: "frontdesk",
    account: process.env.FRONTDESK_ACCOUNT || "frontdesk01",
    password: process.env.FRONTDESK_PASSWORD || "Pass1234",
    expectedSidebarItems: 10,
  },
  {
    name: "groomer",
    account: process.env.GROOMER_ACCOUNT || "groomer01",
    password: process.env.GROOMER_PASSWORD || "Pass1234",
    expectedSidebarItems: 5,
  },
  {
    name: "admin",
    account: process.env.ADMIN_ACCOUNT || "admin01",
    password: process.env.ADMIN_PASSWORD || "Pass1234",
    expectedSidebarItems: 10,
  },
];

const DISABLED_USER = {
  account: process.env.DISABLED_ACCOUNT || "disabled01",
  password: process.env.DISABLED_PASSWORD || "Pass1234",
};

function textOrEmpty(value) {
  return (value || "").trim();
}

async function assertApiSmoke() {
  const api = await request.newContext({ baseURL: API_BASE_URL });
  try {
    const healthResp = await api.get(HEALTH_URL);
    if (!healthResp.ok()) {
      const body = await healthResp.text();
      throw new Error(`Health check failed (${healthResp.status()}): ${body}`);
    }

    const loginResp = await api.post(`${API_BASE_URL}/auth/login`, {
      data: { username: USERS[0].account, password: USERS[0].password },
    });
    if (!loginResp.ok()) {
      const body = await loginResp.text();
      throw new Error(`API login failed (${loginResp.status()}): ${body}`);
    }

    const meResp = await api.get(`${API_BASE_URL}/auth/me`);
    if (!meResp.ok()) {
      const body = await meResp.text();
      throw new Error(`API /auth/me failed (${meResp.status()}): ${body}`);
    }

    console.log("[PASS] API smoke checks (health + login + me)");
  } finally {
    await api.dispose();
  }
}

async function loginViaUiAndAssert(browser, user) {
  const context = await browser.newContext();
  const page = await context.newPage();

  try {
    await page.goto(`${FRONTEND_URL}/login`, { waitUntil: "domcontentloaded" });
    await page.locator(".login-box").waitFor({ state: "visible", timeout: 10000 });

    const accountInput = page.locator(".login-box input[type='text']").first();
    const passwordInput = page.locator(".login-box input[type='password']").first();
    const loginButton = page.locator(".login-box button.btn.btn-primary.w-full").first();

    await accountInput.fill(user.account);
    await passwordInput.fill(user.password);
    await loginButton.click();

    const appContainer = page.locator(".app-container");
    const errorBox = page.locator(".alert.alert-error");

    await Promise.race([
      appContainer.waitFor({ state: "visible", timeout: 10000 }),
      errorBox.waitFor({ state: "visible", timeout: 10000 }),
    ]).catch(() => {});

    if (await errorBox.isVisible().catch(() => false)) {
      throw new Error(`UI login failed for ${user.name}: ${textOrEmpty(await errorBox.textContent())}`);
    }

    if (!(await appContainer.isVisible().catch(() => false))) {
      throw new Error(`Dashboard was not shown for ${user.name}`);
    }

    const roleBadgeText = textOrEmpty(await page.locator(".role-badge").textContent());
    if (!roleBadgeText) {
      throw new Error(`Role badge is empty for ${user.name}`);
    }

    const sidebarItems = await page.locator(".sidebar .sidebar-item").count();
    if (sidebarItems !== user.expectedSidebarItems) {
      throw new Error(
        `Unexpected sidebar item count for ${user.name}. Expected ${user.expectedSidebarItems}, got ${sidebarItems}`
      );
    }

    await page.locator(".logout-btn").click();
    await page.waitForURL(/\/(login)?$/i, { timeout: 10000 });

    console.log(`[PASS] UI login/logout for ${user.name} (role badge: ${roleBadgeText})`);
  } finally {
    await context.close();
  }
}

async function assertDisabledAccountRejected(browser) {
  const context = await browser.newContext();
  const page = await context.newPage();

  try {
    await page.goto(`${FRONTEND_URL}/login`, { waitUntil: "domcontentloaded" });
    await page.locator(".login-box").waitFor({ state: "visible", timeout: 10000 });

    await page.locator(".login-box input[type='text']").first().fill(DISABLED_USER.account);
    await page.locator(".login-box input[type='password']").first().fill(DISABLED_USER.password);
    await page.locator(".login-box button.btn.btn-primary.w-full").first().click();

    const errorBox = page.locator(".alert.alert-error");
    await errorBox.waitFor({ state: "visible", timeout: 10000 });

    const errorText = textOrEmpty(await errorBox.textContent());
    if (!errorText) {
      throw new Error("Disabled user check did not show an error message");
    }

    console.log(`[PASS] Disabled account rejected (${errorText})`);
  } finally {
    await context.close();
  }
}

(async () => {
  let browser;

  try {
    console.log("Starting smoke suite...");
    console.log(`FRONTEND_URL=${FRONTEND_URL}`);
    console.log(`API_BASE_URL=${API_BASE_URL}`);
    console.log(`HEADLESS=${HEADLESS}`);

    await assertApiSmoke();

    browser = await chromium.launch({ headless: HEADLESS, slowMo: SLOW_MO });

    for (const user of USERS) {
      await loginViaUiAndAssert(browser, user);
    }

    await assertDisabledAccountRejected(browser);

    console.log("\nSmoke suite passed.");
  } catch (err) {
    console.error("\nSmoke suite failed.");
    console.error(err && err.stack ? err.stack : err);
    process.exitCode = 1;
  } finally {
    if (browser) {
      await browser.close();
    }
  }
})();
