Feature: 顧客查詢
  櫃檯人員可依電話、姓名或帳號查詢顧客；姓名查詢至少 1 字元，電話與帳號查詢至少 2 字元

  Rule: 姓名查詢至少 1 字元，電話與帳號查詢至少 2 字元

    Example: 以單一字元姓名查詢，操作成功
      Given 使用者以「櫃檯人員」身份登入
      And 會員「陳宜菁」的帳號為「chenyichun01」，電話為「0912345678」
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value |
        | query  | 陳     |
      Then 操作成功
      Then 回傳清單包含帳號為「chenyichun01」的顧客

    Example: 查詢字串長度為 0，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value |
        | query  |       |
      Then 操作失敗

  Rule: 可依姓名查詢顧客（至少 1 字元）

    Example: 依姓名查詢，回傳符合結果
      Given 使用者以「櫃檯人員」身份登入
      And 會員「陳宜菁」的帳號為「chenyichun01」，電話為「0912345678」
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value |
        | query  | 陳宜   |
      Then 操作成功
      Then 回傳清單包含帳號為「chenyichun01」的顧客

  Rule: 可依電話查詢顧客（至少 2 字元）

    Example: 依電話查詢，回傳符合結果
      Given 使用者以「櫃檯人員」身份登入
      And 會員「陳宜菁」的帳號為「chenyichun01」，電話為「0912345678」
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value      |
        | query  | 0912345678 |
      Then 操作成功
      Then 回傳清單包含帳號為「chenyichun01」的顧客

  Rule: 可依帳號查詢顧客（至少 2 字元）

    Example: 依帳號查詢，回傳符合結果
      Given 使用者以「櫃檯人員」身份登入
      And 會員「陳宜菁」的帳號為「chenyichun01」
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value     |
        | query  | chenyichu |
      Then 操作成功
      Then 回傳清單包含帳號為「chenyichun01」的顧客

  Rule: 管理員可執行顧客查詢

    Example: 管理員依姓名查詢顧客，操作成功
      Given 使用者以「管理員」身份登入
      And 會員「陳宜菁」的帳號為「chenyichun01」
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value |
        | query  | 陳宜   |
      Then 操作成功
      Then 回傳清單包含帳號為「chenyichun01」的顧客

  Rule: 訪客與會員不可執行顧客查詢

    Example: 會員嘗試執行顧客查詢，操作失敗
      Given 使用者以「會員」身份登入
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value |
        | query  | 陳宜   |
      Then 操作失敗

    Example: 訪客嘗試執行顧客查詢，操作失敗
      Given 使用者未登入
      When 使用者送出「顧客查詢」請求，帶入底下資料
        | field  | value |
        | query  | 陳宜   |
      Then 操作失敗
