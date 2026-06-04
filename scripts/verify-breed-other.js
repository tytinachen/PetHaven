// 驗證：會員新增寵物，品種選「其他（手動輸入）」後輸入框是否可打字
const { chromium } = require('playwright');

const BASE = process.env.BASE || 'http://localhost:5173';

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const logs = [];
  page.on('console', m => logs.push(`[console] ${m.text()}`));
  page.on('pageerror', e => logs.push(`[pageerror] ${e.message}`));

  try {
    await page.goto(BASE + '/login', { waitUntil: 'domcontentloaded' });
    // 等 WASM 掛載並渲染出登入帳號框
    await page.waitForSelector('input[placeholder="請輸入帳號"]', { timeout: 30000 });

    // 登入 member01 / Pass1234（login tab：placeholder「請輸入帳號」/「請輸入密碼」）
    await page.fill('input[placeholder="請輸入帳號"]', 'member01');
    await page.fill('input[placeholder="請輸入密碼"]', 'Pass1234');
    await page.click('button.btn-primary:has-text("登入")');
    await page.waitForURL(/\/dashboard/, { timeout: 15000 });
    await page.waitForTimeout(1200);

    // 進「寵物資料」分頁（側邊欄）
    await page.click('text=寵物資料');
    await page.waitForTimeout(1000);

    // 開啟新增寵物表單（按鈕文字「新增寵物」）
    await page.getByText('新增寵物').first().click();
    await page.waitForTimeout(700);

    // 找到品種的 select（含「其他（手動輸入）」option），選它
    const selects = await page.$$('select');
    let breedSelect = null;
    for (const s of selects) {
      const html = await s.innerHTML();
      if (html.includes('其他（手動輸入）')) { breedSelect = s; break; }
    }
    if (!breedSelect) throw new Error('找不到含「其他（手動輸入）」的品種下拉選單');

    await breedSelect.selectOption('__other__');
    await page.waitForTimeout(400);

    // 找出現的「請輸入品種」輸入框
    const input = await page.$('input[placeholder="請輸入品種"]');
    if (!input) throw new Error('選了「其他」後，沒有出現「請輸入品種」輸入框 → BUG: 輸入框未出現');

    // 嘗試打字
    await input.click();
    await input.type('柴柴混米克斯', { delay: 60 });
    await page.waitForTimeout(300);
    const val = await input.inputValue();

    console.log('RESULT input value =', JSON.stringify(val));
    if (val.includes('柴柴混米克斯') || val.replace(/\s/g,'') === '柴柴混米克斯') {
      console.log('PASS: 輸入框可正常打字');
    } else {
      console.log('FAIL: 打字後值不正確 → BUG 重現。實際值:', JSON.stringify(val));
    }
  } catch (e) {
    console.log('ERROR:', e.message);
  } finally {
    if (logs.length) console.log('--- page logs ---\n' + logs.join('\n'));
    await browser.close();
  }
})();
