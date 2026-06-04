Feature: 管理旅宿資源
  系統管理員可管理旅宿資源；底層以個別房間（lodging_rooms）為單位進行 CRUD，管理介面按 pet_type_scope 分組顯示統計數量。

  Rule: 管理員可新增旅宿房間

    Example: 管理員成功新增一間貓用房間
      Given 使用者以「管理員」身份登入
      When 使用者送出「新增旅宿房間」請求，帶入底下資料
        | field          | value  |
        | name           | 貓房A-1 |
        | pet_type_scope | 貓     |
        | capacity       | 1      |
        | is_active      | true   |
      Then 操作成功
      Then 新房間的 name 為「貓房A-1」
      Then 新房間的 pet_type_scope 為「貓」

  Rule: 管理員可修改旅宿房間資訊（容量、環境參數）

    Example: 管理員成功修改房間容量
      Given 使用者以「管理員」身份登入
      And 旅宿房間已存在，room_id 為「room-001」
      When 使用者送出「修改旅宿房間」請求，room_id 為「room-001」，帶入底下資料
        | field    | value |
        | capacity | 2     |
      Then 操作成功
      Then 房間「room-001」的 capacity 為「2」

    Example: 管理員成功更新房間環境參數
      Given 使用者以「管理員」身份登入
      And 旅宿房間已存在，room_id 為「room-002」
      When 使用者送出「修改旅宿房間」請求，room_id 為「room-002」，帶入底下資料
        | field     | value   |
        | env_notes | 溫度20-26°C，濕度45-60% |
      Then 操作成功
      Then 房間「room-002」的 env_notes 包含「20-26°C」

  Rule: 管理員可停用旅宿房間

    Example: 管理員成功停用旅宿房間
      Given 使用者以「管理員」身份登入
      And 旅宿房間已存在，room_id 為「room-003」，is_active 為「true」
      When 使用者送出「停用旅宿房間」請求，room_id 為「room-003」
      Then 操作成功
      Then 房間「room-003」的 is_active 為「false」

  Rule: 管理介面可依 pet_type_scope 分組查看各類房間數量

    Example: 管理員查看各類型旅宿房間統計
      Given 使用者以「管理員」身份登入
      And 系統中有 3 間 pet_type_scope 為「貓」的啟用房間
      And 系統中有 2 間 pet_type_scope 為「狗」的啟用房間
      When 使用者送出「查看旅宿資源統計」請求
      Then 操作成功
      Then 回傳清單中「貓」的啟用房間數為「3」
      Then 回傳清單中「狗」的啟用房間數為「2」

  Rule: 非管理員不可管理旅宿資源

    Example: 櫃檯人員嘗試新增旅宿房間，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「新增旅宿房間」請求，帶入底下資料
        | field          | value  |
        | name           | 貓房B-1 |
        | pet_type_scope | 貓     |
        | capacity       | 1      |
        | is_active      | true   |
      Then 操作失敗
