Feature: 提交評價
  會員可在預約狀態為「已完成」且該預約尚無評價記錄時提交評價（review_enabled 為衍生條件，不存在於 ERM 欄位）。
  評價內容包含：1–5 星評分（前端星星選擇器）、文字心得（選填）、照片（選填，可自行上傳或引用美容師填寫的前後對比照）。

  Rule: 只有狀態為「已完成」且尚無評價記錄的預約才可提交評價

    Example: 會員對已完成且尚無評價的預約提交評價成功
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「已完成」，屬於該會員
      And 「appt-001」在 reviews 表中無對應記錄
      When 使用者送出「提交評價」請求，appointment_id 為「appt-001」，帶入底下資料
        | field   | value          |
        | rating  | 5              |
        | comment | 服務非常好，很推薦 |
      Then 操作成功

    Example: 會員對「待服務」狀態的預約提交評價，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，屬於該會員
      When 使用者送出「提交評價」請求，appointment_id 為「appt-002」，帶入底下資料
        | field   | value  |
        | rating  | 5      |
        | comment | 很好    |
      Then 操作失敗

    Example: 會員對「服務完成_待交付」狀態的預約提交評價，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-003」，狀態為「服務完成_待交付」，屬於該會員
      When 使用者送出「提交評價」請求，appointment_id 為「appt-003」，帶入底下資料
        | field   | value  |
        | rating  | 4      |
        | comment | 不錯    |
      Then 操作失敗

  Rule: 訪客不可提交評價

    Example: 訪客嘗試提交評價，操作失敗
      Given 使用者未登入
      When 使用者送出「提交評價」請求，appointment_id 為「appt-001」，帶入底下資料
        | field   | value |
        | rating  | 5     |
        | comment | 好     |
      Then 操作失敗

  Rule: 會員只可評價自己的預約

    Example: 會員嘗試評價他人的預約，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-other」，狀態為「已完成」，屬於其他會員
      When 使用者送出「提交評價」請求，appointment_id 為「appt-other」，帶入底下資料
        | field   | value |
        | rating  | 5     |
        | comment | 好     |
      Then 操作失敗
