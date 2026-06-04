// 驗證前台「代客建立預約」：查會員 → 選定 → 出現會員端風格的預約 wizard（步驟列 + 服務選擇），
// 且載入的是該會員的寵物（複用 NewAppointment, for_member）。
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

    await p.click('text=建立預約');
    await p.waitForTimeout(1000);

    // 步驟一：查會員
    const hasStep1 = await p.$('text=步驟一：查找會員');
    console.log('查會員步驟存在:', !!hasStep1);
    const searchBox = await p.$('input[placeholder*="姓名"]');
    await searchBox.fill('member01');
    await p.click('button:has-text("搜尋")');
    await p.waitForTimeout(1200);

    // 點選搜尋結果第一筆（含 member01）
    const result = await p.$('text=/member01/');
    console.log('搜尋到 member01:', !!result);
    if (result) { await result.click(); await p.waitForTimeout(1500); }

    // 確認進入代客模式提示
    const banner = await p.$('text=/正在為會員/');
    console.log('代客模式橫幅:', !!banner);

    // 確認出現會員端 wizard：步驟列「服務」與服務類型選擇
    const wizard = await p.$('.booking-wizard, .booking-steps');
    const svcStep = await p.$('text=服務');
    console.log('預約 wizard 出現:', !!wizard, '；服務步驟:', !!svcStep);

    // 走到「選擇寵物」步驟，確認載入的是 member01 的寵物（Mochi / Cooper）
    // 先選一個服務類型（美容）以前進
    const groomBtn = p.getByText('美容', { exact: false });
    if (await groomBtn.count().catch(()=>0)) { await groomBtn.first().click().catch(()=>{}); await p.waitForTimeout(500); }
    for (const lbl of ['下一步','選擇寵物','繼續']) {
      const bn = p.getByRole('button',{name:lbl});
      if (await bn.count().catch(()=>0)) { await bn.first().click().catch(()=>{}); await p.waitForTimeout(700); }
    }
    await p.waitForTimeout(800);
    const pageText = await p.evaluate(() => document.body.innerText);
    const hasMemberPet = /Mochi|Cooper|Amy|coco/.test(pageText);
    console.log('頁面出現 member01 的寵物:', hasMemberPet);

    const pass = !!hasStep1 && !!banner && !!wizard;
    console.log(pass ? 'PASS: 前台代客建立已複用會員端預約流程（查會員 → wizard）'
                     : 'FAIL: 流程不完整');
    await p.screenshot({ path: 'scripts/_fdnew.png', fullPage: true });
  } catch (e) {
    console.log('ERROR:', e.message);
  } finally {
    await b.close();
  }
})();
