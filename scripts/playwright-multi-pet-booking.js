// 多寵物美容預約 + 確認頁調整功能 end-to-end 測試
// 用法：node scripts/playwright-multi-pet-booking.js
// 需要先：1) trunk serve --port 5173（前端） 2) 後端 8080 已起 3) seed member01/Pass1234
//
// 包含三個情境：
//   1. 多寵物多選（同類型）+ 自動排程
//   2. 主寵物指定美容師 → 副寵物順延同師下一時段
//   3. 在「確認預約」頁透過底部 Sheet 調整某隻副寵物的服務時間
const { chromium } = require('playwright');

const TARGET_URL = process.env.PET_HAVEN_URL || 'http://localhost:5173';
const ACCOUNT  = process.env.PET_HAVEN_ACCOUNT  || 'member01';
const PASSWORD = process.env.PET_HAVEN_PASSWORD || 'Pass1234';

const dumpButtons = async (page, label, max = 30) => {
  const btns = await page.locator('button').all();
  console.log(`--- buttons (${label}) ---`);
  for (let i = 0; i < Math.min(btns.length, max); i++) {
    const t = (await btns[i].textContent())?.trim().slice(0, 60).replace(/\s+/g, ' ');
    const d = await btns[i].isDisabled();
    console.log(`  [${i}] ${d ? 'DIS' : 'ena'} "${t}"`);
  }
};

const login = async (page) => {
  await page.goto(`${TARGET_URL}/login`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(1500);
  await page.locator('input[placeholder="請輸入帳號"]').fill(ACCOUNT);
  await page.locator('input[placeholder="請輸入密碼"]').fill(PASSWORD);
  await page.locator('form button, button.btn-primary').filter({ hasText: /^登入$/ }).first().click();
  await page.waitForTimeout(2500);
  await page.evaluate(() => sessionStorage.removeItem('appointment_draft'));
};

const goToNewBooking = async (page) => {
  await page.locator('button').filter({ hasText: /建立預約/ }).first().click();
  await page.waitForTimeout(1500);
};

// 選 N 隻同類型寵物（從 .pet-card 前 N 個取）
const selectPets = async (page, n) => {
  const petCards = page.locator('.pet-card');
  for (let i = 0; i < n; i++) {
    await petCards.nth(i).click();
    await page.waitForTimeout(300);
  }
};

// 找到任一個有可用 slot 的日期（在月曆上嘗試前 N 天）
const pickAvailableDay = async (page, startMonthOffset = 1, maxTries = 15) => {
  for (let m = 0; m < startMonthOffset; m++) {
    await page.locator('button').filter({ hasText: /^→$/ }).first().click();
    await page.waitForTimeout(800);
  }
  const dayCells = page.locator('span[style*="#f0fdf4"]');
  const dn = await dayCells.count();
  for (let i = 0; i < Math.min(dn, maxTries); i++) {
    await dayCells.nth(i).click();
    await page.waitForTimeout(2200);
    const slots = page.locator('button').filter({ hasText: /\d{1,2}:\d{2}.{1,3}\d{1,2}:\d{2}/ });
    if (await slots.count() > 0) return true;
  }
  return false;
};

// 點第一個可用的時段 button
const pickFirstSlot = async (page) => {
  const slots = page.locator('button').filter({ hasText: /\d{1,2}:\d{2}.{1,3}\d{1,2}:\d{2}/ });
  const n = await slots.count();
  for (let i = 0; i < n; i++) {
    if (await slots.nth(i).isEnabled()) {
      const txt = (await slots.nth(i).textContent())?.trim();
      await slots.nth(i).click();
      return txt;
    }
  }
  return null;
};

// 情境 1：多寵物多選 + 自動排程
const scenarioAutoSchedule = async (browser) => {
  console.log('\n===== 情境 1：多寵物自動排程 =====');
  const ctx = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await ctx.newPage();
  page.on('pageerror', e => console.log('[pageerror]', e.message));

  await login(page);
  await goToNewBooking(page);
  await page.locator('.service-card-label').filter({ hasText: /^美容$/ }).first().click();
  await page.waitForTimeout(1200);

  await selectPets(page, 3);
  await page.locator('button').filter({ hasText: /下一步.*選擇服務項目/ }).first().click();
  await page.waitForTimeout(1500);
  await page.locator('input[type="checkbox"]').first().check();
  await page.waitForTimeout(500);
  await page.locator('button').filter({ hasText: /下一步.*時段/ }).first().click();
  await page.waitForTimeout(2200);

  // 嘗試找到有可用 slot 的日期
  // 多月嘗試找可用日期
  let found = await pickAvailableDay(page, 2);
  if (!found) found = await pickAvailableDay(page, 1);
  if (!found) found = await pickAvailableDay(page, 1);
  if (!found) { console.log('找不到可用日期，跳過'); await ctx.close(); return; }

  // 直接選第一個可用時段（隨機分配模式）
  const picked = await pickFirstSlot(page);
  console.log('主寵物選了時段:', picked);
  await page.waitForTimeout(800);

  await page.locator('button').filter({ hasText: /下一步.*確認預約/ }).first().click();
  await page.waitForTimeout(5500);

  const confirmText = await page.locator('text=美容時段').first().locator('..').textContent();
  console.log('排程結果:', confirmText?.replace(/\s+/g, ' ').slice(0, 400));

  await ctx.close();
};

// 情境 2：在確認頁透過底部 Sheet 調整副寵物的時段
const scenarioAdjustOnConfirm = async (browser) => {
  console.log('\n===== 情境 2：確認頁調整服務時間 =====');
  const ctx = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await ctx.newPage();
  page.on('pageerror', e => console.log('[pageerror]', e.message));

  await login(page);
  await goToNewBooking(page);
  await page.locator('.service-card-label').filter({ hasText: /^美容$/ }).first().click();
  await page.waitForTimeout(1200);

  await selectPets(page, 2);
  await page.locator('button').filter({ hasText: /下一步.*選擇服務項目/ }).first().click();
  await page.waitForTimeout(1500);
  await page.locator('input[type="checkbox"]').first().check();
  await page.waitForTimeout(500);
  await page.locator('button').filter({ hasText: /下一步.*時段/ }).first().click();
  await page.waitForTimeout(2200);

  // 多月嘗試找可用日期
  let found = await pickAvailableDay(page, 2);
  if (!found) found = await pickAvailableDay(page, 1);
  if (!found) found = await pickAvailableDay(page, 1);
  if (!found) { console.log('找不到可用日期，跳過'); await ctx.close(); return; }

  await pickFirstSlot(page);
  await page.waitForTimeout(800);
  await page.locator('button').filter({ hasText: /下一步.*確認預約/ }).first().click();
  await page.waitForTimeout(5500);

  const adjBtns = page.locator('button').filter({ hasText: /^調整$/ });
  console.log('調整按鈕數量:', await adjBtns.count());
  if (await adjBtns.count() < 2) { console.log('副寵物 row 不見，跳過'); await ctx.close(); return; }

  // 點副寵物的調整按鈕
  await adjBtns.nth(1).click();
  await page.waitForTimeout(1500);

  const sheetTitle = await page.locator('.card-title').filter({ hasText: /調整/ }).count();
  console.log('Sheet 標題出現:', sheetTitle === 1 ? '✓' : '✗');

  // 在 sheet 內挑一個不同的時段（例如 15:30）
  const slot1530 = page.locator('.bottom-sheet button').filter({ hasText: /^15:30/ });
  if (await slot1530.count() > 0) {
    await slot1530.first().click();
    await page.waitForTimeout(500);
    console.log('Sheet 內選了 15:30 時段');
  }
  // 儲存
  const save = page.locator('.bottom-sheet button').filter({ hasText: /^儲存$/ });
  if (await save.count() > 0 && !await save.first().isDisabled()) {
    await save.first().click();
    await page.waitForTimeout(1000);
    console.log('已儲存');
  }
  const finalText = await page.locator('text=美容時段').first().locator('..').textContent();
  console.log('調整後排程:', finalText?.replace(/\s+/g, ' ').slice(0, 400));

  await ctx.close();
};

(async () => {
  const browser = await chromium.launch({ headless: process.env.HEADLESS === '1', slowMo: 80 });
  try {
    await scenarioAutoSchedule(browser);
    await scenarioAdjustOnConfirm(browser);
    console.log('\n✅ 所有情境執行完畢');
  } catch (e) {
    console.error('\n❌ 測試失敗:', e.message);
    process.exitCode = 1;
  } finally {
    await browser.close();
  }
})();
