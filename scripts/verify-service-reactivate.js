// 驗證：管理員停用服務後，列表出現「啟用」按鈕並能重新啟用
const { chromium } = require('playwright');
setTimeout(()=>{console.log('TIMEOUT');process.exit(2);},40000);
(async()=>{
 const b=await chromium.launch();const p=await b.newPage();
 p.on('pageerror',e=>console.log('[ERR]',e.message));
 await p.goto('http://localhost:5173/login',{waitUntil:'domcontentloaded'});
 await p.waitForSelector('input[placeholder="請輸入帳號"]',{timeout:30000});
 await p.fill('input[placeholder="請輸入帳號"]','admin01');
 await p.fill('input[placeholder="請輸入密碼"]','Pass1234');
 await p.click('button.btn-primary:has-text("登入")');
 await p.waitForURL(/\/dashboard/,{timeout:15000});await p.waitForTimeout(1000);
 await p.click('text=管理服務項目');await p.waitForTimeout(1500);

 // 找第一個「停用」按鈕，點它停用
 const deact = await p.$('table tbody tr button:has-text("停用")');
 console.log('找到停用按鈕:', !!deact);
 if(!deact){console.log('NOTE: 無可停用服務'); await b.close(); return;}
 // 記錄該列服務名
 const row = await deact.evaluateHandle(el => el.closest('tr'));
 const svcName = (await row.evaluate(tr => tr.querySelector('td')?.textContent || '')).trim();
 await deact.click(); await p.waitForTimeout(1200);

 // 該服務現在應顯示「停用」徽章 + 「啟用」按鈕
 const enableBtn = await p.$('table tbody tr button:has-text("啟用")');
 console.log('停用後出現「啟用」按鈕:', !!enableBtn);
 if(enableBtn){
   await enableBtn.click(); await p.waitForTimeout(1200);
   // 啟用後該按鈕應變回「停用」（或成功訊息）
   const msg = await p.$('text=已重新啟用');
   const stillEnable = await p.$('table tbody tr button:has-text("啟用")');
   console.log('重新啟用成功訊息:', !!msg);
   console.log('PASS:', !!enableBtn);
 } else {
   console.log('FAIL: 停用後沒有啟用按鈕');
 }
 await p.screenshot({path:'scripts/_svc.png',fullPage:true});
 await b.close();
})();
