Feature: 寵物資料管理
  會員可管理自有寵物資料；櫃檯可代辦；美容師可讀取服務所需資料；訪客不可操作

  Rule: 訪客不可存取寵物資料

    Example: 訪客嘗試建立寵物資料，操作失敗
      Given 使用者未登入
      When 使用者送出「建立寵物資料」請求，帶入底下資料
        | field    | value |
        | name     | Mochi   |
        | pet_type | 貓    |
      Then 操作失敗

  Rule: 會員只可管理自有寵物資料

    Example: 會員成功建立自有寵物資料
      Given 使用者以「會員」身份登入
      When 使用者送出「建立寵物資料」請求，帶入底下資料
        | field    | value |
        | name     | Mochi   |
        | pet_type | 貓    |
      Then 操作成功
      Then 新寵物資料的 name 為「Mochi」
      Then 新寵物資料的 pet_type 為「貓」

    Example: 會員嘗試修改他人寵物資料，操作失敗
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-other-001」，擁有者為其他會員
      When 使用者送出「修改寵物資料」請求，pet_id 為「pet-other-001」，帶入底下資料
        | field | value |
        | name  | Coco   |
      Then 操作失敗

  Rule: 寵物類型為必填欄位

    Example: 未填寵物類型，建立寵物資料失敗
      Given 使用者以「會員」身份登入
      When 使用者送出「建立寵物資料」請求，帶入底下資料
        | field    | value |
        | name     | Mochi   |
        | pet_type |       |
      Then 操作失敗

  Rule: 年齡若有填寫，須為正整數

    Example: 年齡填入非正整數，建立寵物資料失敗
      Given 使用者以「會員」身份登入
      When 使用者送出「建立寵物資料」請求，帶入底下資料
        | field    | value |
        | name     | Mochi   |
        | pet_type | 貓    |
        | age      | -1    |
      Then 操作失敗

    Example: 年齡填入 0，建立寵物資料失敗
      Given 使用者以「會員」身份登入
      When 使用者送出「建立寵物資料」請求，帶入底下資料
        | field    | value |
        | name     | Mochi   |
        | pet_type | 貓    |
        | age      | 0     |
      Then 操作失敗

  Rule: 照片格式須為 JPG 或 PNG

    Example: 上傳不支援格式的照片，操作失敗
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「上傳寵物照片」請求，pet_id 為「pet-001」，檔案格式為「gif」
      Then 操作失敗

  Rule: 照片超過 5MB 時系統自動壓縮；壓縮後仍超過 5MB 則拒絕上傳

    Example: 上傳 8MB 照片，系統壓縮後成功
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「上傳寵物照片」請求，pet_id 為「pet-001」，檔案大小為「8MB」，格式為「jpg」，壓縮後大小為「3MB」
      Then 操作成功

    Example: 上傳照片壓縮後仍超過 5MB，拒絕上傳
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「上傳寵物照片」請求，pet_id 為「pet-001」，檔案大小為「12MB」，格式為「jpg」，壓縮後大小為「6MB」
      Then 操作失敗

  Rule: 寵物特殊需求（飲食、用藥、行為特性、群養設定）可記錄並帶入預約備註

    Example: 會員為寵物填寫特殊需求
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「更新寵物特殊需求」請求，pet_id 為「pet-001」，帶入底下資料
        | field           | value               |
        | diet            | 低鹽飼料             |
        | medication_name | 心臟藥               |
        | medication_dose | 0.5顆               |
        | medication_freq | 每日一次             |
        | behavior        | 怕陌生人             |
        | group_housing   | false               |
      Then 操作成功
      Then 寵物資料的 diet 為「低鹽飼料」
      Then 寵物資料的 medication_name 為「心臟藥」

  Rule: 小動物額外可記錄溫濕度偏好與環境需求

    Example: 會員為倉鼠填寫溫濕度偏好
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-002」，類型為「倉鼠/天竺鼠」
      When 使用者送出「更新寵物特殊需求」請求，pet_id 為「pet-002」，帶入底下資料
        | field            | value   |
        | temp_preference  | 22-25°C |
        | humidity_pref    | 50-60%  |
        | env_equipment    | 跑輪     |
      Then 操作成功
      Then 寵物資料的 temp_preference 為「22-25°C」

  Rule: 櫃檯可代替會員建立或修改寵物資料

    Example: 櫃檯代辦建立寵物資料成功
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「建立寵物資料」請求，帶入底下資料
        | field          | value    |
        | owner_user_id  | user-010 |
        | name           | Bagel     |
        | pet_type       | 狗       |
      Then 操作成功
      Then 新寵物資料的 owner_user_id 為「user-010」
      Then 新寵物資料的 name 為「Bagel」

    Example: 櫃檯代辦修改寵物資料成功
      Given 使用者以「櫃檯人員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」，擁有者為「user-010」
      When 使用者送出「修改寵物資料」請求，pet_id 為「pet-001」，帶入底下資料
        | field | value |
        | name  | Bagel 2 |
      Then 操作成功
      Then 寵物資料「pet-001」的 name 為「Bagel 2」

  Rule: 美容師可讀取服務所需寵物資料，但不可修改

    Example: 美容師查看寵物資料成功
      Given 使用者以「美容師」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「查看寵物資料」請求，pet_id 為「pet-001」
      Then 操作成功

    Example: 美容師嘗試修改寵物資料，操作失敗
      Given 使用者以「美容師」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「修改寵物資料」請求，pet_id 為「pet-001」，帶入底下資料
        | field | value |
        | name  | Coco   |
      Then 操作失敗

  Rule: 品種選「其他（手動輸入）」時，須出現可打字的品種輸入欄
  # 各新增 / 編輯寵物表單一致：選「其他（手動輸入）」即顯示文字輸入框供自由輸入品種。

    Example: 選擇「其他（手動輸入）」後品種輸入框出現且可打字
      Given 使用者在「新增寵物」表單
      When 使用者於品種下拉選擇「其他（手動輸入）」
      Then 出現「請輸入品種」文字輸入框
      Then 使用者可於該輸入框輸入任意品種文字，送出後存為該寵物品種

  Rule: 上傳的寵物照片需以該張照片正確呈現於介面
  # 後端將照片存於 /uploads/pets/... 並由後端服務該靜態資源；前端顯示時須以後端 origin
  # 組出完整 URL（避免相對路徑落到前端 port 而取不到圖）。

    Example: 上傳照片後，寵物卡片以該照片顯示
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者成功上傳一張 JPG 照片
      Then 寵物卡片的圖片來源指向後端提供的 /uploads/pets/ 路徑
      Then 該圖片可正確載入顯示（非破圖、非預設品種圖）
