Feature: 提交異常回報
  美容師在服務過程中遇到需額外向會員告知或提醒的特殊情況時，可自主決定是否提交異常回報；訪客與會員不可提交

  Rule: 美容師可提交異常回報，須填寫描述與嚴重程度

    Example: 美容師成功提交異常回報
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」
      When 使用者送出「提交異常回報」請求，appointment_id 為「appt-001」，帶入底下資料
        | field    | value              |
        | content  | 寵物對梳毛過程有明顯抗拒行為 |
        | severity | 輕微               |
      Then 操作成功
      Then 異常回報的 appointment_id 為「appt-001」
      Then 異常回報的 content 為「寵物對梳毛過程有明顯抗拒行為」
      Then 異常回報的 severity 為「輕微」

  Rule: 異常回報內容不可為空

    Example: 異常回報描述為空，操作失敗
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」
      When 使用者送出「提交異常回報」請求，appointment_id 為「appt-001」，帶入底下資料
        | field    | value |
        | content  |       |
        | severity | 輕微   |
      Then 操作失敗

  Rule: 嚴重程度須為合法值（輕微 / 中度 / 嚴重）

    Example: 嚴重程度填入非合法值，操作失敗
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」
      When 使用者送出「提交異常回報」請求，appointment_id 為「appt-001」，帶入底下資料
        | field    | value    |
        | content  | 寵物異常  |
        | severity | 非常嚴重  |
      Then 操作失敗

  Rule: 訪客不可提交異常回報

    Example: 訪客嘗試提交異常回報，操作失敗
      Given 使用者未登入
      When 使用者送出「提交異常回報」請求，appointment_id 為「appt-001」，帶入底下資料
        | field    | value  |
        | content  | 狀況異常 |
        | severity | 輕微    |
      Then 操作失敗

  Rule: 會員不可提交異常回報

    Example: 會員嘗試提交異常回報，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」
      When 使用者送出「提交異常回報」請求，appointment_id 為「appt-001」，帶入底下資料
        | field    | value  |
        | content  | 狀況異常 |
        | severity | 輕微    |
      Then 操作失敗

