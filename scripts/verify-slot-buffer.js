// 驗證：available-slots 的 booked 判斷有含 30 分鐘清潔 buffer，
// 與建立預約時的衝突檢查口徑一致（不再出現「選位可選、確認卻衝突」）。
//
// 場景：用 member01 指定 Vivian(id=4) 預約「基礎洗澡(60min)」於某未來日 09:00。
// 該預約鎖區間 = [09:00, 10:00+30min=10:30)。
// 接著查 available-slots：
//   - 09:00 slot 應為 booked（直接重疊）
//   - 10:00 slot 應為 booked（落在 buffer 內；修正前會錯標成 bookable）
const API = process.env.API || 'http://localhost:8080/api';

async function login(account, pw) {
  const r = await fetch(`${API}/auth/login`, {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username: account, password: pw }),
  });
  const j = await r.json();
  const token = j.sessionToken || (j.data && j.data.sessionToken);
  if (!token) throw new Error('login failed: ' + JSON.stringify(j));
  return token;
}
const H = (t) => ({ 'Content-Type': 'application/json', 'X-Session-Id': t });

// 找未來最近的週一，回傳該日 09:00 的 epoch ms（系統時區）
function nextMondayAt(hour) {
  const d = new Date();
  d.setHours(hour, 0, 0, 0);
  do { d.setDate(d.getDate() + 1); } while (d.getDay() !== 1);
  return d;
}

(async () => {
  try {
    const token = await login('member01', 'Pass1234');

    const mon = nextMondayAt(9);
    const dateStr = `${mon.getFullYear()}-${String(mon.getMonth()+1).padStart(2,'0')}-${String(mon.getDate()).padStart(2,'0')}`;
    const svcAt = mon.getTime();

    // 建立指定美容師預約：Vivian(4) 基礎洗澡(svc 1) Cooper(pet 2) @ 09:00
    const body = {
      pet_id: 2,
      booking_type: '美容',
      grooming_items: [{ service_id: 1, service_at: svcAt, groomer_id: 4 }],
    };
    const cr = await fetch(`${API}/appointments`, { method: 'POST', headers: H(token), body: JSON.stringify(body) });
    const cj = await cr.json();
    if (!cr.ok) throw new Error('建立預約失敗: ' + JSON.stringify(cj));
    console.log('建立預約 OK:', cj.appointmentNo || cj.appointmentId, '@', dateStr, '09:00, Vivian, 基礎洗澡');

    // 查 available-slots
    const sr = await fetch(`${API}/services/available-slots?pet_id=2&date=${dateStr}&service_ids=1`, { headers: H(token) });
    const sj = await sr.json();
    const slots = (sj.slots || sj.data?.slots || sj).filter(s => s.groomerId === 4);

    const find = (hhmm) => slots.find(s => s.slotStart === hhmm);
    const s0900 = find('09:00');
    const s1000 = find('10:00');
    console.log('09:00 slot:', s0900 ? s0900.type : '(無)');
    console.log('10:00 slot:', s1000 ? s1000.type : '(無)');

    let pass = true;
    if (!s0900 || s0900.type !== 'booked') { pass = false; console.log('FAIL: 09:00 應為 booked'); }
    // 10:00 落在 [09:00,10:30) buffer 內 → 應 booked
    if (s1000 && s1000.type === 'bookable') { pass = false; console.log('FAIL: 10:00 仍標 bookable → buffer 未納入（bug 未修）'); }
    if (s1000 && s1000.type === 'booked') { console.log('OK: 10:00 正確標為 booked（buffer 已納入）'); }

    console.log(pass ? 'PASS: 選位口徑與建立預約一致' : 'FAIL: 仍有不一致');

    // 清理：取消剛建立的預約
    const apptId = cj.appointmentId;
    if (apptId) {
      await fetch(`${API}/appointments/${apptId}/cancel`, { method: 'PUT', headers: H(token), body: JSON.stringify({ reason: '測試清理' }) });
      console.log('已取消測試預約 #' + apptId);
    }
  } catch (e) {
    console.log('ERROR:', e.message);
  }
})();
