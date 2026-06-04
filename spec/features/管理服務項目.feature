Feature: 管理服務項目
  管理員可新增、修改、停用服務項目；非管理員不可操作

  Rule: 管理員可新增服務項目

    Example: 管理員成功新增一筆美容服務項目
      Given 使用者以「管理員」身份登入
      When 使用者送出「新增服務項目」請求，帶入底下資料
        | field        | value |
        | service_type | 美容   |
        | name         | 洗澡剪毛 |
        | duration_min | 60    |
        | price        | 800   |
        | is_active    | true  |
      Then 操作成功
      Then 新服務項目的 name 為「洗澡剪毛」
      Then 新服務項目的 is_active 為「true」

  Rule: 管理員可修改服務項目資訊

    Example: 管理員修改服務項目的價格成功
      Given 使用者以「管理員」身份登入
      And 服務項目已存在，service_id 為「svc-001」
      When 使用者送出「修改服務項目」請求，service_id 為「svc-001」，帶入底下資料
        | field | value |
        | price | 1000  |
      Then 操作成功
      Then 服務項目「svc-001」的 price 為「1000」

  Rule: 管理員可停用服務項目

    Example: 管理員將服務項目停用成功
      Given 使用者以「管理員」身份登入
      And 服務項目已存在，service_id 為「svc-002」，is_active 為「true」
      When 使用者送出「停用服務項目」請求，service_id 為「svc-002」
      Then 操作成功
      Then 服務項目「svc-002」的 is_active 為「false」

  Rule: 管理員可重新啟用先前停用的服務項目

    Example: 管理員將已停用的服務項目重新啟用成功
      Given 使用者以「管理員」身份登入
      And 服務項目已存在，service_id 為「svc-002」，is_active 為「false」
      When 使用者送出「啟用服務項目」請求，service_id 為「svc-002」
      Then 操作成功
      Then 服務項目「svc-002」的 is_active 為「true」

    Example: 服務管理清單同時列出啟用與停用項目，停用者可重新啟用
      Given 使用者以「管理員」身份登入
      And 服務項目已存在，service_id 為「svc-002」，is_active 為「false」
      When 使用者開啟「管理服務項目」清單
      Then 清單包含 service_id 為「svc-002」的項目
      Then 該項目顯示「啟用」按鈕

    Example: 非管理員不可重新啟用服務項目
      Given 使用者以「櫃檯人員」身份登入
      And 服務項目已存在，service_id 為「svc-002」，is_active 為「false」
      When 使用者送出「啟用服務項目」請求，service_id 為「svc-002」
      Then 操作失敗

  Rule: 管理員可設定服務項目適用的寵物類型

    Example: 管理員為服務項目新增適用寵物類型成功
      Given 使用者以「管理員」身份登入
      And 服務項目已存在，service_id 為「svc-001」
      When 使用者送出「更新服務適用寵物類型」請求，service_id 為「svc-001」，帶入底下資料
        | pet_type |
        | 貓       |
        | 狗       |
      Then 操作成功
      Then 服務項目「svc-001」的適用寵物類型包含「貓」
      Then 服務項目「svc-001」的適用寵物類型包含「狗」

  Rule: 非管理員不可管理服務項目

    Example: 櫃檯人員嘗試新增服務項目，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「新增服務項目」請求，帶入底下資料
        | field        | value |
        | service_type | 美容   |
        | name         | 洗澡   |
        | duration_min | 30    |
        | price        | 500   |
        | is_active    | true  |
      Then 操作失敗
