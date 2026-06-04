Feature: 管理員工帳號
  系統管理員可新增員工帳號、停用帳號、以及進行角色異動

  Rule: 管理員新增員工帳號時，僅提供姓名/角色/電話，系統自動分配帳號與預設密碼
  # 角色僅可為 Front Desk 或 Groomer，不可為 Administrator。
  # 帳號 = 角色前綴（fd / gr）+ 4 位流水號（同前綴最大號 +1），例 fd0001、gr0001（四位數）。
  # 預設密碼 = "PetHaven" + 職稱大寫（FD / GR） + 手機末 3 碼，例 PetHavenFD888。

    Example: 管理員成功新增前台人員帳號，系統自動分配 fd 帳號與預設密碼
      Given 使用者以「管理員」身份登入
      And 目前尚無任何 fd 開頭的員工帳號
      When 使用者送出「新增員工帳號」請求，帶入底下資料
        | field | value      |
        | name  | 小美        |
        | role  | 櫃檯人員    |
        | phone | 0900222888 |
      Then 操作成功
      Then 新員工帳號的 account 為「fd0001」
      Then 新員工帳號的 預設密碼 為「PetHavenFD888」
      Then 新員工帳號的 role 為「櫃檯人員」
      Then 新員工帳號的 account_status 為「啟用」
      Then 新員工帳號的 is_first_login 為「true」

    Example: 第二個前台人員帳號取得下一個流水號 fd0002
      Given 使用者以「管理員」身份登入
      And 已存在員工帳號「fd0001」
      When 使用者送出「新增員工帳號」請求，帶入底下資料
        | field | value      |
        | name  | 小華        |
        | role  | 櫃檯人員    |
        | phone | 0911100777 |
      Then 操作成功
      Then 新員工帳號的 account 為「fd0002」
      Then 新員工帳號的 預設密碼 為「PetHavenFD777」

    Example: 管理員成功新增美容師帳號，分配 gr 帳號
      Given 使用者以「管理員」身份登入
      And 目前尚無任何 gr 開頭的員工帳號
      When 使用者送出「新增員工帳號」請求，帶入底下資料
        | field | value      |
        | name  | 阿芸        |
        | role  | 美容師      |
        | phone | 0955666123 |
      Then 操作成功
      Then 新員工帳號的 account 為「gr0001」
      Then 新員工帳號的 預設密碼 為「PetHavenGR123」

    Example: 管理員嘗試新增管理員帳號，操作失敗
      Given 使用者以「管理員」身份登入
      When 使用者送出「新增員工帳號」請求，帶入底下資料
        | field | value      |
        | name  | 某管理員    |
        | role  | 管理員      |
        | phone | 0955111222 |
      Then 操作失敗

    Example: 電話格式不符，新增員工帳號失敗
      Given 使用者以「管理員」身份登入
      When 使用者送出「新增員工帳號」請求，帶入底下資料
        | field | value     |
        | name  | 格式錯誤   |
        | role  | 櫃檯人員   |
        | phone | 12345     |
      Then 操作失敗

  Rule: 新建員工以系統分配的帳號與預設密碼登入後，首次登入須強制改密碼

    Example: 以分配帳號 fd0001 與預設密碼登入，導向首次改密碼
      Given 已存在員工帳號「fd0001」，預設密碼為「PetHavenFD888」且 is_first_login 為「true」
      When 使用者以帳號「fd0001」、密碼「PetHavenFD888」登入
      Then 操作成功
      Then 系統導向「首次改密碼」流程

  Rule: 管理員可停用員工帳號

    Example: 管理員成功停用員工帳號
      Given 使用者以「管理員」身份登入
      And 員工帳號「groomer01」的狀態為「啟用」
      When 使用者送出「停用員工帳號」請求，帶入底下資料
        | field    | value     |
        | username | groomer01 |
      Then 操作成功
      Then 員工帳號「groomer01」的 status 為「停用」

  Rule: 管理員可重新啟用已停用的員工帳號

    Example: 管理員成功重新啟用員工帳號
      Given 使用者以「管理員」身份登入
      And 員工帳號「groomer01」的狀態為「停用」
      When 使用者送出「啟用員工帳號」請求，帶入底下資料
        | field    | value     |
        | username | groomer01 |
      Then 操作成功
      Then 員工帳號「groomer01」的 status 為「啟用」

  Rule: 管理員可進行員工角色異動

    Example: 管理員成功異動員工角色
      Given 使用者以「管理員」身份登入
      And 員工帳號「staff01」的角色為「美容師」
      When 使用者送出「異動員工角色」請求，帶入底下資料
        | field    | value    |
        | username | staff01  |
        | role     | 櫃檯人員  |
      Then 操作成功
      Then 員工帳號「staff01」的 role 為「櫃檯人員」

  Rule: 非管理員不可管理員工帳號

    Example: 櫃檯人員嘗試新增員工帳號，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「新增員工帳號」請求，帶入底下資料
        | field    | value      |
        | username | newstaff02 |
        | role     | 美容師      |
        | phone    | 0966777888 |
      Then 操作失敗
