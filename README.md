# 布袋風雲 BUDAI COAST (布袋GTA) — Rust 全端官方網站

本專案為《布袋風雲 BUDAI COAST》遊戲官方網站的 **100% Rust 前後端全端架構**，可直接上傳至 GitHub 並搭配 GitHub Actions 自動建置。

- **正式遊戲入口**：[https://budai-gta.ai.studio](https://budai-gta.ai.studio)
- **後端 (Backend)**：`Axum 0.7` + `Tokio` + `Tower-HTTP`（提供 REST API、更新日誌與玩家許願看板 JSON 持久化、靜態資源託管）
- **前端 (Frontend)**：`Yew 0.21 (CSR / WebAssembly)` + `Trunk` + `Tailwind CSS`（雙主角介紹、1:1 布袋↔北門海岸雷達、第一人稱雙表盤戰損模擬器、2.35:1 電影過場預覽、更新日誌即時同步）

## 快速開始

### 1. 安裝 Rust 與 WASM 工具鏈
```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

### 2. 本機開發模式（前後端熱重載）
開啟兩個終端機視窗：
```bash
# 終端機 1：啟動 Axum 後端 API (Port 8080)
cargo run -p budai-backend

# 終端機 2：啟動 Yew + Trunk 前端開發伺服器 (Port 3000，自動代理 /api 到 8080)
cd frontend && trunk serve --open
```

### 3. 正式環境單一伺服器建置
```bash
cd frontend && trunk build --release
cd .. && cargo run --release -p budai-backend
```
建置完成後，開啟 `http://localhost:8080` 即可由 Axum 後端直接提供 `frontend/dist` 與 `/api/*`。

## 上傳至 GitHub
```bash
git init
git add .
git commit -m "Initial commit: Budai Coast Rust fullstack website"
git branch -M main
git remote add origin https://github.com/<你的帳號>/budai-coast-web.git
git push -u origin main
```

## API 端點一覽
- `GET /api/health` — 伺服器健康檢查
- `GET /api/changelog` — 取得遊戲完整更新日誌 (`data/changelog.json`)
- `POST /api/changelog` — 新增或同步遊戲版本紀錄
- `GET /api/requests` — 取得玩家請求更新看板 (`data/requests.json`)
- `POST /api/requests` — 發佈新的玩家更新請求
- `POST /api/requests/:id/upvote` — 為更新請求附議 +1

## 部署到 GitHub Pages（免費靜態代管）
本專案已內建 `.github/workflows/deploy-pages.yml` 與靜態備援機制（當沒有後端伺服器時，會自動讀取 `frontend/data/*.json` 並以瀏覽器 `localStorage` 儲存新增的許願與更新紀錄）：

1. 將整個專案 `git push` 到你的 GitHub 倉庫（`main` 或 `master` 分支）。
2. 前往 GitHub 倉庫頁面 → **Settings** → 左側選單 **Pages**。
3. 在 **Build and deployment** → **Source** 選擇 **GitHub Actions**。
4. 等待約 2 分鐘讓 `Deploy Budai Coast to GitHub Pages` 執行完成，即可透過 `https://<你的帳號>.github.io/<倉庫名稱>/` 開啟網站！
