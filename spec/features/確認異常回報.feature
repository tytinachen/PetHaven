Feature: 確認異常回報
  櫃檯人員可查看異常回報並標記已確認；非櫃檯人員不可操作

  Rule: 櫃檯人員可將未確認的異常回報標記為已確認

    Example: 櫃檯成功確認異常回報
      Given 使用者以「櫃檯人員」身份登入
      And 異常回報已存在，incident_id 為「inc-001」，acknowledged_by_front_desk 為「false」
      When 使用者送出「確認異常回報」請求，incident_id 為「inc-001」
      Then 操作成功
      Then 異常回報「inc-001」的 acknowledged_by_front_desk 為「true」

  Rule: 已確認的異常回報不可重複確認

    Example: 異常回報已確認，再次確認操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 異常回報已存在，incident_id 為「inc-002」，acknowledged_by_front_desk 為「true」
      When 使用者送出「確認異常回報」請求，incident_id 為「inc-002」
      Then 操作失敗

  Rule: 非櫃檯人員不可確認異常回報

    Example: 美容師嘗試確認異常回報，操作失敗
      Given 使用者以「美容師」身份登入
      And 異常回報已存在，incident_id 為「inc-001」，acknowledged_by_front_desk 為「false」
      When 使用者送出「確認異常回報」請求，incident_id 為「inc-001」
      Then 操作失敗

    Example: 會員嘗試確認異常回報，操作失敗
      Given 使用者以「會員」身份登入
      And 異常回報已存在，incident_id 為「inc-001」，acknowledged_by_front_desk 為「false」
      When 使用者送出「確認異常回報」請求，incident_id 為「inc-001」
      Then 操作失敗
