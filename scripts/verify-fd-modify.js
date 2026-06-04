// 驗證前台「查看每日排程」的修改面板已具備會員端能力：
// 選定美容項目後 (1) 出現「取消此項」(2) 出現可用時段 slot 選擇器（非純 time input）
const { chromium } = require('playwright');
const BASE = process.env.BASE || 'http://localhost:5173';
setTimeout(() => { console.log('TIMEOUT'); process.exit(2); }, 40000);

(async () => {
  const b = await chromium.launch();
  const p = await b.newPage();
  p.on('pageerror', e => console.log('[pageerror]', e.message));
  try {
    await p.goto(BASE + '/login', { waitUntil: 'domcontentloaded' });
    await p.waitForSelector('input[placeholder="請輸入帳號"]', { timeout: 30000 });
    await p.fill('input[placeholder="請輸入帳號"]', 'frontdesk01');
    await p.fill('input[placeholder="請輸入密碼"]', 'Pass1234');
    await p.click('button.btn-primary:has-text("登入")');
    await p.waitForURL(/\/dashboard/, { timeout: 15000 });
    await p.waitForTimeout(1000);
    await p.click('text=查看每日排程');
    await p.waitForTimeout(1500);

    // 找一列「待服務」且類型含「美容」的預約，點該列的「修改」按鈕
    const rowCount = await p.$$eval('table tbody tr', trs => trs.length);
    let clicked = false;
    const trs = await p.$$('table tbody tr');
    for (const tr of trs) {
      const tds = await tr.$$('td');
      if (tds.length < 6) continue;
      const type = (await tds[3].textContent() || '').trim();
      const status = (await tds[5].textContent() || '').trim();
      if (status === '待服務' && type.includes('美容')) {
        const modBtn = await tr.$('button:has-text("修改")');
        if (modBtn) { await modBtn.click(); clicked = true; break; }
      }
    }
    console.log('共', rowCount, '列；點到待服務美容的修改鈕:', clicked);
    if (!clicked) { console.log('NOTE: 找不到待服務美容預約可測，請看截圖'); await p.screenshot({path:'scripts/_fdmod.png',fullPage:true}); await b.close(); return; }
    await p.waitForTimeout(800);

    // 面板出現「協助修改預約」標題
    const panel = await p.$('text=協助修改預約');
    console.log('修改面板開啟:', !!panel);

    // 選擇美容項目（下拉第一個非 0 選項）
    const sel = await p.$('select.input');
    if (sel) {
      const opts = await sel.$$eval('option', os => os.map(o => o.value).filter(v => v !== '0'));
      if (opts[0]) { await sel.selectOption(opts[0]); await p.waitForTimeout(1200); }
    }

    // 驗證：取消此項 按鈕出現
    const cancelItemBtn = await p.$('button:has-text("取消此項")');
    console.log('「取消此項」按鈕:', !!cancelItemBtn);

    // 驗證：出現「可用時段」標籤，且不再有 type=time 的純時間輸入
    const hasSlotLabel = await p.$('text=可用時段');
    const timeInputs = await p.$$('input[type="time"]');
    console.log('「可用時段」區塊:', !!hasSlotLabel, '；殘留 time input 數:', timeInputs.length);

    const pass = !!panel && !!cancelItemBtn && !!hasSlotLabel && timeInputs.length === 0;
    console.log(pass ? 'PASS: 前台修改面板已具備會員端能力（取消單項 + slot 選擇）'
                     : 'FAIL: 仍缺少能力，請看上方旗標與截圖');
    await p.screenshot({ path: 'scripts/_fdmod.png', fullPage: true });
  } catch (e) {
    console.log('ERROR:', e.message);
  } finally {
    await b.close();
  }
})();
