Feature: 提交諮詢
  會員可提交諮詢訊息；訪客不可

  Rule: 會員可提交諮詢訊息

    Example: 會員成功提交諮詢訊息
      Given 使用者以「會員」身份登入
      When 使用者送出「提交諮詢」請求，帶入底下資料
        | field   | value              |
        | content | 請問有提供貓咪洗澡服務嗎？ |
      Then 操作成功
      Then 新諮詢的 status 為「未回覆」

  Rule: 諮詢內容不可為空

    Example: 諮詢內容為空，提交失敗
      Given 使用者以「會員」身份登入
      When 使用者送出「提交諮詢」請求，帶入底下資料
        | field   | value |
        | content |       |
      Then 操作失敗

  Rule: 訪客不可提交諮詢

    Example: 訪客嘗試提交諮詢，操作失敗
      Given 使用者未登入
      When 使用者送出「提交諮詢」請求，帶入底下資料
        | field   | value        |
        | content | 有提供哪些服務？ |
      Then 操作失敗

  Rule: 美容師不可提交諮詢

    Example: 美容師嘗試提交諮詢，操作失敗
      Given 使用者以「美容師」身份登入
      When 使用者送出「提交諮詢」請求，帶入底下資料
        | field   | value        |
        | content | 有提供哪些服務？ |
      Then 操作失敗
