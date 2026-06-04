# PetHaven 執行說明

## 取得專案

```bash
git clone https://github.com/<your-username>/PetHaven.git
cd PetHaven
```

---

## 前置需求

| 工具 | 版本 |
|------|------|
| Java JDK | 21 |
| Maven | 3.9+ |
| Rust + `cargo` | stable |
| `trunk` | 最新版 |
| PostgreSQL | 14+ |

---

## 步驟一：建立資料庫

### 首次建立（全新）

```bash
# 建立資料庫使用者與資料庫
psql -U postgres -c "CREATE USER pethaven WITH PASSWORD 'pethaven_secret';"
psql -U postgres -c "CREATE DATABASE pet_haven OWNER pethaven;"

# 建立資料表（schema）
psql -U pethaven -d pet_haven -f database/schema.sql

# 匯入種子資料
psql -U pethaven -d pet_haven -f database/init.sql
```

### 重建乾淨的資料庫（砍掉舊的重來）

若需要清空所有資料重新建立（例如資料髒了或 schema 有變動）：

> ⚠️ `DROP DATABASE` 會清掉所有資料且無法復原。執行前請先停掉後端
> （`kill $(lsof -ti:8080)`），否則資料庫仍有連線時無法刪除。
> `pethaven` 使用者建過一次即可重用，這裡只需重建 database。

```bash
# 刪除舊資料庫並重新建立
psql -U postgres -c "DROP DATABASE IF EXISTS pet_haven;"
psql -U postgres -c "CREATE DATABASE pet_haven OWNER pethaven;"

# 重新灌入 schema 與種子資料
psql -U pethaven -d pet_haven -f database/schema.sql
psql -U pethaven -d pet_haven -f database/init.sql
```

> 若想使用不同的資料庫名稱（例如另開 `pet_haven_test`），記得啟動後端時
> 將 `DB_NAME` 環境變數（或 `.env`）一併改為相同名稱。

> 💡 種子資料 `init.sql` 已內含預設測試帳號（密碼皆為 `Pass1234`，
> 詳見下方[預設帳號](#預設帳號)）。每次重建並重新匯入 `init.sql` 後，
> 這些帳號都會一併還原。

---

## 步驟二：設定環境變數

```bash
cp .env.example .env
# .env 預設值即可直接使用，若有自訂密碼請修改對應欄位
```

---

## 步驟三：啟動 Backend（Java + Tomcat）

```bash
cd backend

# 編譯並打包成含依賴的 JAR
mvn clean package -q

# 執行（讀取 .env 環境變數）
DB_NAME=pet_haven \
DB_USER=pethaven \
DB_PASS=pethaven_secret \
SESSION_SECRET=change_me_in_production_use_random_32_chars \
java -jar target/pet-haven-backend.jar
```

Backend 啟動後監聽 **`http://localhost:8080`**

---

## 步驟四：啟動 Frontend（Rust/WASM）

```bash
cd frontend

# 安裝 trunk（若尚未安裝）
cargo install trunk

# 編譯並啟動開發伺服器
trunk serve
```

Frontend 啟動後監聽 **`http://localhost:5173`**（或 `:3000`），會直接呼叫
Backend API（`http://localhost:8080/api`）。Backend 已內建 CORS 設定，允許
`localhost:5173` / `localhost:3000` 來源，無需額外反向代理。

開啟瀏覽器至 **`http://localhost:5173`** 即可使用系統。

---

## 路由對照

| 路徑 | 對應 |
|------|------|
| `http://localhost:5173/` | Frontend（WASM SPA） |
| `http://localhost:8080/api/` | Backend API |
| `http://localhost:8080/health` | Backend 健康檢查 |

---

## 預設帳號

| 角色 | 帳號 | 密碼 |
|------|------|------|
| 系統管理員 | `admin01` | `Pass1234` |
| 前台人員 | `frontdesk01` | `Pass1234` |
| 美容師 | `groomer01` | `Pass1234` |
| 會員 | `member01` | `Pass1234` |

---

## 確認服務正常

```bash
# 確認 Frontend 正在運行
curl http://localhost:5173

# 確認 Backend API 回應
curl http://localhost:8080/health

# 確認資料庫連線
psql -U pethaven -d pet_haven -c "SELECT COUNT(*) FROM users;"
```

---

## 停止服務

```bash
# 停止 Frontend（trunk serve：在該終端機按 Ctrl+C）

# 停止 Backend（找到 PID 後中止）
kill $(lsof -ti:8080)
```
