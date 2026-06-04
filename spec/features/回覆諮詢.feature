Feature: 回覆諮詢
  櫃檯人員可查看未回覆諮詢並回覆；管理員可查看

  Rule: 櫃檯人員可回覆未回覆的諮詢

    Example: 櫃檯回覆未回覆諮詢，狀態更新為「已回覆」
      Given 使用者以「櫃檯人員」身份登入
      And 諮詢已存在，consultation_id 為「consult-001」，狀態為「未回覆」
      When 使用者送出「回覆諮詢」請求，consultation_id 為「consult-001」，帶入底下資料
        | field   | value               |
        | reply   | 是的，我們提供貓咪美容服務。 |
      Then 操作成功
      Then 諮詢「consult-001」的 status 為「已回覆」
      Then 諮詢「consult-001」的 reply 不為空

  Rule: 回覆內容不可為空

    Example: 回覆內容為空，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 諮詢已存在，consultation_id 為「consult-001」，狀態為「未回覆」
      When 使用者送出「回覆諮詢」請求，consultation_id 為「consult-001」，帶入底下資料
        | field | value |
        | reply |       |
      Then 操作失敗

  Rule: 非櫃檯人員不可回覆諮詢

    Example: 會員嘗試回覆諮詢，操作失敗
      Given 使用者以「會員」身份登入
      And 諮詢已存在，consultation_id 為「consult-001」，狀態為「未回覆」
      When 使用者送出「回覆諮詢」請求，consultation_id 為「consult-001」，帶入底下資料
        | field | value    |
        | reply | 有的，有服務。 |
      Then 操作失敗

    Example: 美容師嘗試回覆諮詢，操作失敗
      Given 使用者以「美容師」身份登入
      And 諮詢已存在，consultation_id 為「consult-001」，狀態為「未回覆」
      When 使用者送出「回覆諮詢」請求，consultation_id 為「consult-001」，帶入底下資料
        | field | value    |
        | reply | 有的，有服務。 |
      Then 操作失敗

  Rule: 回覆內容需可被會員端取得（content 與 status 雙向同步）

    Example: 櫃檯回覆後，發問會員可在自身諮詢清單看到回覆內容
      Given 使用者以「會員」身份登入，帳號為「member01」
      And 已提交一筆諮詢，consultation_id 為「consult-002」，狀態為「未回覆」
      And 使用者以「櫃檯人員」身份登入
      When 使用者送出「回覆諮詢」請求，consultation_id 為「consult-002」，帶入底下資料
        | field   | value                       |
        | content | 您好，本月底前可預約週末時段。 |
      Then 操作成功
      And 使用者切換回「會員」身份「member01」
      When 使用者查詢自身諮詢清單
      Then 諮詢「consult-002」的 status 為「已回覆」
      And 諮詢「consult-002」的 repliedContent 為「您好，本月底前可預約週末時段。」
      And 諮詢「consult-002」的 repliedAt 不為空

  Rule: 櫃檯端「未回覆清單」可用 status 篩選

    Example: 櫃檯查詢未回覆清單，僅取得 status=未回覆 的諮詢
      Given 使用者以「櫃檯人員」身份登入
      And 系統中存在多筆諮詢，包含「未回覆」與「已回覆」
      When 使用者查詢諮詢清單並帶入 status=「未回覆」
      Then 清單中所有諮詢的 status 皆為「未回覆」
      And 清單不包含 status 為「已回覆」的諮詢
