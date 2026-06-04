// 驗證前台「查看每日排程」：(1) 有搜尋欄並能過濾 (2) 排序為狀態分區 + 分區內服務時間由近到遠
const { chromium } = require('playwright');
const BASE = process.env.BASE || 'http://localhost:5173';
setTimeout(() => { console.log('TIMEOUT'); process.exit(2); }, 40000);

const RANK = { '待交付':0,'服務完成_待交付':0,'待客戶確認':1,'待服務':2,'進行中':3,'已完成':4,'已取消':5 };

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

    // 1) 搜尋欄存在
    const hasSearch = await p.$('input[placeholder="搜尋預約編號 / 會員 / 寵物"]');
    console.log('搜尋欄存在:', !!hasSearch);

    // 讀表格列：每列取 狀態(第6欄) 與 時間(第5欄)
    const readRows = async () => p.$$eval('table tbody tr', trs => trs.map(tr => {
      const td = tr.querySelectorAll('td');
      return { time: (td[4]?.textContent || '').trim(), status: (td[5]?.textContent || '').trim() };
    }));
    let rows = await readRows();
    console.log('列數:', rows.length);
    rows.slice(0, 12).forEach(r => console.log('  ', r.status, '|', r.time));

    // 2) 驗證排序：狀態 rank 不遞減；同 rank 內時間升冪
    let ok = true, prevRank = -1, prevTime = '';
    for (const r of rows) {
      const rank = RANK[r.status] ?? 6;
      if (rank < prevRank) { ok = false; console.log('FAIL: 狀態分區順序錯誤 at', r.status); break; }
      if (rank === prevRank) {
        // 時間字串格式 YYYY-MM-DD HH:mm（旅宿為區間，取前段）可字典序比較
        const t = r.time.slice(0, 16);
        if (prevTime && t && t < prevTime) { ok = false; console.log('FAIL: 同分區時間非升冪', prevTime, '>', t); break; }
        prevTime = t || prevTime;
      } else { prevTime = r.time.slice(0,16); }
      prevRank = rank;
    }
    console.log(ok ? 'PASS: 排序符合（狀態分區 + 時間由近到遠）' : 'FAIL: 排序不符');

    // 3) 搜尋過濾：輸入第一列會員名的一部分，確認列數變少或全含該關鍵字
    if (hasSearch && rows.length > 0) {
      // 用某筆預約編號前幾碼搜尋
      const firstNo = (await p.$$eval('table tbody tr td:first-child', els => els.map(e=>e.textContent.trim())))[0] || '';
      const kw = firstNo.slice(0, 8);
      if (kw) {
        await hasSearch.fill(kw);
        await p.waitForTimeout(500);
        const after = await readRows();
        const noCol = await p.$$eval('table tbody tr td:first-child', els => els.map(e=>e.textContent.trim()));
        const allMatch = noCol.every(n => n.toLowerCase().includes(kw.toLowerCase()));
        console.log(`搜尋 "${kw}": ${rows.length} → ${after.length} 列, 全部符合關鍵字: ${allMatch}`);
        console.log(allMatch && after.length <= rows.length ? 'PASS: 搜尋過濾正常' : 'FAIL: 搜尋過濾異常');
      }
    }
    await p.screenshot({ path: 'scripts/_fd_sched.png', fullPage: true });
  } catch (e) {
    console.log('ERROR:', e.message);
  } finally {
    await b.close();
  }
})();
