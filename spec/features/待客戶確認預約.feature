Feature: 待客戶確認預約（FR-AD-07-A）
  當資源異動建立後，受影響的預約 status 變為「待客戶確認」。
  客戶 / 櫃檯可代為「接受改派」或「取消」。
  系統會在距服務時間 24h 前自動把仍未回覆者視同接受。

  Rule: 會員可在「我的預約」看到待客戶確認標籤並選擇接受 / 取消

    Example: 會員接受系統的自動改派
      Given 預約 #100 因房間維修被系統自動改派至「貓房A-2」
      And 該預約 status = 待客戶確認
      And 使用者以該預約的會員身份登入
      When 使用者送出「PUT /appointments/100/confirm-accept」
      Then 操作成功（HTTP 200）
      Then 預約 #100 status 變為「待服務」
      Then audit_logs 新增一筆「客戶接受改派」紀錄

    Example: 會員選擇取消預約（場館公休，無替代資源）
      Given 預約 #101 因場館公休被推到「待客戶確認」，系統無法自動改派
      And 使用者以該預約的會員身份登入
      When 使用者送出「PUT /appointments/101/confirm-cancel」
      Then 操作成功
      Then 預約 #101 status 變為「已取消」
      Then 該預約所有 service items 變為「已取消」
      Then 該預約佔用的 resource_locks 全部釋放（deleted_at 設置）
      Then audit_logs 新增「客戶取消改派」紀錄

  Rule: 會員只能對自己的預約執行確認動作

    Example: 會員嘗試接受別人的預約
      Given 預約 #200 屬於 member02
      When member01 送出「PUT /appointments/200/confirm-accept」
      Then 操作失敗（HTTP 403）「只能操作自己的預約」

  Rule: 確認 endpoint 僅作用於「待客戶確認」狀態

    Example: 預約已是「待服務」，再呼叫 confirm-accept 失敗
      Given 預約 #300 status = 待服務
      When 會員送出「PUT /appointments/300/confirm-accept」
      Then 操作失敗（HTTP 400）「預約狀態不是「待客戶確認」」

  Rule: 櫃檯可代客戶操作

    Example: 櫃檯人員代客戶取消預約
      Given 預約 #400 status = 待客戶確認，屬於 member03
      When 櫃檯人員 frontdesk01 送出「PUT /appointments/400/confirm-cancel」
      Then 操作成功（不受 member_user_id 比對限制）
      Then 預約 status = 已取消

  Rule: 櫃檯 / 管理員可協助修改「待客戶確認」預約，修改成功後自動推回「待服務」

    Example: 櫃檯人員代客戶改期美容預約
      Given 預約 #401 status = 待客戶確認，屬於 member03，含一個美容 item #50
      When 櫃檯人員 frontdesk01 送出「PUT /appointments/401/items/50」帶 service_at = 新時間
      Then 操作成功（HTTP 200）
      Then 預約 #401 status 自動變回「待服務」
      Then audit_logs 新增「修改預約」紀錄，after_json 含「"context":"after_pending_confirm"」

    Example: 櫃檯人員代客戶改旅宿區間
      Given 預約 #402 status = 待客戶確認，屬於 member03，為旅宿預約
      When 櫃檯送出「PUT /appointments/402」帶新的 check_in_at、check_out_at
      Then 操作成功；status 推回「待服務」

  Rule: 會員不可直接修改「待客戶確認」狀態的預約

    Example: 會員嘗試對「待客戶確認」預約執行 modify
      Given 預約 #403 status = 待客戶確認，屬於 member01
      When member01 送出「PUT /appointments/403/items/{itemId}」
      Then 操作失敗（HTTP 403）
      Then 訊息提示應為「『待客戶確認』狀態請使用「接受新安排」或「取消預約」按鈕；如需改期請聯繫櫃檯」

  Rule: 24h 自動接受（背景排程）

    Example: 接近服務時間仍未回覆，系統自動推回「待服務」
      Given 預約 #500 status = 待客戶確認，service_at 在 23.5 小時後
      When 系統排程執行（PendingConfirmationScheduler.tick）
      Then 預約 #500 status 自動變為「待服務」
      Then audit_logs 新增「自動接受改派」紀錄

    Example: 服務時間還遠，不會被自動接受
      Given 預約 #501 status = 待客戶確認，service_at 在 48 小時後
      When 系統排程執行
      Then 預約 #501 仍為「待客戶確認」

  Rule: 取消 / 改期皆不產生費用（後付制）

    Example: 客戶因資源異動取消預約，不產生費用變動
      Given 預約 #600 status = 待客戶確認，未產生 payment_records
      When 使用者執行 confirm-cancel
      Then 預約 status = 已取消
      Then payment_records 無新增退款紀錄（因尚未付款）

  Rule: 「我的預約」/「所有預約」清單包含「待客戶確認」狀態

    Example: 會員 GET /appointments?type=upcoming 包含待客戶確認
      Given 會員 member01 有 1 筆「待服務」+ 1 筆「待客戶確認」預約
      When member01 GET /appointments?type=upcoming
      Then 回應包含兩筆預約
