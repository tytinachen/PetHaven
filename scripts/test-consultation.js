// 驗證「會員提交諮詢 → 櫃檯回覆 → 會員端可看見」全流程
// 用法：node scripts/test-consultation.js
// 預設打 http://localhost:8080；可用 BASE 環境變數覆寫
// 跑完會自動清掉本次新建的諮詢，避免污染會員介面
const { execSync } = require('node:child_process');
const BASE = (process.env.BASE || 'http://localhost:8080') + '/api';
const PG_HOST = process.env.PGHOST || 'localhost';
const PG_USER = process.env.PGUSER || 'postgres';
const PG_PASSWORD = process.env.PGPASSWORD || 'postgres';
const PG_DB = process.env.PGDATABASE || 'pet_haven';

function cleanup(consultationId) {
  if (!consultationId) return;
  try {
    execSync(`psql -h ${PG_HOST} -U ${PG_USER} -d ${PG_DB} -c "DELETE FROM consultations WHERE id = ${consultationId};"`, {
      env: { ...process.env, PGPASSWORD: PG_PASSWORD },
      stdio: 'pipe',
    });
    console.log(`[cleanup] 已刪除測試諮詢 id=${consultationId}`);
  } catch (e) {
    console.warn(`[cleanup] 無法刪除 id=${consultationId}:`, e.message);
  }
}

async function login(username, password) {
  const r = await fetch(`${BASE}/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username, password }),
  });
  const text = await r.text();
  if (!r.ok) throw new Error(`login ${username} ${r.status} ${text}`);
  return JSON.parse(text);
}

async function call(method, path, sessionToken, body) {
  const r = await fetch(`${BASE}${path}`, {
    method,
    headers: {
      'Content-Type': 'application/json',
      ...(sessionToken ? { 'X-Session-Id': sessionToken } : {}),
    },
    body: body ? JSON.stringify(body) : undefined,
  });
  const text = await r.text();
  let json = null;
  try { json = JSON.parse(text); } catch (_) {}
  return { status: r.status, json, text };
}

(async () => {
  const mem = await login('member01', 'Pass1234');
  console.log('[1] 會員登入 OK, role =', mem.role);

  const submit = await call('POST', '/consultations', mem.sessionToken, {
    content: '請問貴店週末是否開放美容預約?',
  });
  console.log('[2] 會員提交諮詢 =>', submit.status, submit.json);
  const cid = submit.json?.consultationId;
  if (!cid) throw new Error('failed to submit consultation');

  const fd = await login('frontdesk01', 'Pass1234');
  console.log('[3] 櫃檯登入 OK, role =', fd.role);

  const pending = await call('GET', '/consultations?status=未回覆', fd.sessionToken);
  const found = (pending.json || []).find((c) => c.id === cid);
  console.log('[4] 櫃檯未回覆清單包含新諮詢:', !!found);
  if (!found) throw new Error('pending list missed the new consultation');

  const replyText = '您好，週末美容時段全日皆可預約，建議提前 3 天預訂。';
  const reply = await call('POST', `/consultations/${cid}/reply`, fd.sessionToken, {
    content: replyText,
  });
  console.log('[5] 櫃檯回覆 =>', reply.status, reply.json);

  const myList = await call('GET', '/consultations', mem.sessionToken);
  const mine = (myList.json || []).find((c) => c.id === cid);
  console.log('[6] 會員端取回該筆：');
  console.log('    status         =', mine?.status);
  console.log('    repliedContent =', mine?.repliedContent);
  console.log('    repliedAt      =', mine?.repliedAt);

  const ok =
    mine?.status === '已回覆' &&
    mine?.repliedContent === replyText &&
    typeof mine?.repliedAt === 'number' && mine.repliedAt > 0;
  console.log(ok ? '\n✅ 諮詢回覆已正確送達會員端' : '\n❌ 諮詢回覆未正確顯示');

  cleanup(cid);
  process.exit(ok ? 0 : 1);
})().catch((e) => { console.error(e); process.exit(2); });
