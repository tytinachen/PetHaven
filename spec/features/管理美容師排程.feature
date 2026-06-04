Feature: 管理美容師排程
  系統管理員可管理美容師可承接的服務項目與可用時段

  Rule: 管理員可更新美容師可承接的服務項目

    Example: 管理員成功更新美容師可承接項目
      Given 使用者以「管理員」身份登入
      And 員工帳號「groomer01」的角色為「美容師」
      When 使用者送出「更新美容師可承接項目」請求，帶入底下資料
        | field     | value             |
        | groomer   | groomer01         |
        | services  | 洗澡,剪毛,染色         |
      Then 操作成功
      Then 美容師「groomer01」的 services 為「洗澡,剪毛,染色」

  Rule: 管理員可更新美容師可用時段

    Example: 管理員成功更新美容師可用時段
      Given 使用者以「管理員」身份登入
      And 員工帳號「groomer01」的角色為「美容師」
      When 使用者送出「更新美容師可用時段」請求，帶入底下資料
        | field    | value                   |
        | groomer  | groomer01               |
        | weekdays | 週一,週二,週三,週四,週五      |
        | slots    | 09:00,13:00,15:00       |
      Then 操作成功
      Then 美容師「groomer01」的 slots 包含「09:00」
      Then 美容師「groomer01」的 slots 包含「13:00」

  Rule: 非管理員不可管理美容師排程

    Example: 美容師嘗試修改自己的可承接項目，操作失敗
      Given 使用者以「美容師」身份登入
      When 使用者送出「更新美容師可承接項目」請求，帶入底下資料
        | field    | value     |
        | groomer  | groomer01 |
        | services | 洗澡       |
      Then 操作失敗

    Example: 櫃檯人員嘗試更新美容師可用時段，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「更新美容師可用時段」請求，帶入底下資料
        | field   | value     |
        | groomer | groomer01 |
        | slots   | 10:00     |
      Then 操作失敗
