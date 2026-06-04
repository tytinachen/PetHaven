// 驗證：新增寵物上傳照片後，介面以該照片呈現（img src 指向後端、且實際載入成功）
const { chromium } = require('playwright');
const path = require('path');
const fs = require('fs');

const BASE = process.env.BASE || 'http://localhost:5173';

// 用一張既有的上傳圖當作要上傳的測試檔（確保是合法 JPEG）
const SRC_IMG = path.resolve(__dirname, '../backend/uploads/pets/member02-10-00001.jpg');

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const errs = [];
  page.on('pageerror', e => errs.push('[pageerror] ' + e.message));

  try {
    if (!fs.existsSync(SRC_IMG)) throw new Error('找不到測試圖: ' + SRC_IMG);

    await page.goto(BASE + '/login', { waitUntil: 'domcontentloaded' });
    await page.waitForSelector('input[placeholder="請輸入帳號"]', { timeout: 30000 });
    await page.fill('input[placeholder="請輸入帳號"]', 'member01');
    await page.fill('input[placeholder="請輸入密碼"]', 'Pass1234');
    await page.click('button.btn-primary:has-text("登入")');
    await page.waitForURL(/\/dashboard/, { timeout: 15000 });
    await page.waitForTimeout(1200);

    await page.click('text=寵物資料');
    await page.waitForTimeout(1000);
    await page.getByText('新增寵物').first().click();
    await page.waitForTimeout(700);

    const uniqueName = '照片測試' + Date.now().toString().slice(-5);
    // 名稱：表單第一個 text input
    const textInputs = await page.$$('input[type="text"]');
    await textInputs[0].fill(uniqueName);

    // 上傳照片
    const fileInput = await page.$('input[type="file"]');
    if (!fileInput) throw new Error('找不到檔案上傳欄位');
    await fileInput.setInputFiles(SRC_IMG);
    await page.waitForTimeout(500);

    // 送出新增（表單內 class=btn-primary 的「新增」）
    await page.locator('button.btn-primary', { hasText: '新增' }).first().click();
    // 等面板關閉（成功後 panel 清空）
    await page.waitForTimeout(3000);

    // 在寵物卡片/表格中找到剛新增的寵物，檢查其圖片
    // 取所有 img，找 src 含 /uploads/pets/ 的那張
    const imgs = await page.$$eval('img', els => els.map(e => ({
      src: e.src, w: e.naturalWidth, h: e.naturalHeight
    })));
    const uploaded = imgs.filter(i => i.src.includes('/uploads/pets/'));
    console.log('新增寵物名稱:', uniqueName);
    console.log('找到 uploads 圖片數:', uploaded.length);
    uploaded.forEach(i => console.log('  src=' + i.src + '  naturalWidth=' + i.w));

    if (uploaded.length === 0) {
      console.log('FAIL: 介面上沒有任何 src 指向 /uploads/pets/ 的照片');
    } else {
      const okHost = uploaded.every(i => i.src.startsWith('http://localhost:8080/uploads/'));
      const okLoaded = uploaded.every(i => i.w > 0);
      if (okHost && okLoaded) {
        console.log('PASS: 照片 src 指向後端 :8080 且成功載入 (naturalWidth>0)');
      } else {
        console.log('FAIL: okHost=' + okHost + ' okLoaded=' + okLoaded +
          ' → 若 host 不對表示沒導到後端；naturalWidth=0 表示載入失敗(破圖)');
      }
    }
  } catch (e) {
    console.log('ERROR:', e.message);
  } finally {
    if (errs.length) console.log('--- page errors ---\n' + errs.join('\n'));
    await browser.close();
  }
})();
