use crate::models::{ChangelogEntry, UpdateRequest};
use gloo_net::http::Request;
use serde_json::json;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

fn save_local_storage<T: serde::Serialize>(key: &str, data: &T) {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            if let Ok(json) = serde_json::to_string(data) {
                let _ = storage.set_item(key, &json);
            }
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct UpdatesProps {
    pub logs: Vec<ChangelogEntry>,
    pub requests: Vec<UpdateRequest>,
    pub on_reload: Callback<()>,
}

#[function_component(UpdatesSection)]
pub fn updates_section(props: &UpdatesProps) -> Html {
    let active_tag = use_state(|| "all".to_string());
    let search_query = use_state(String::new);
    let paste_text = use_state(String::new);
    let sync_msg = use_state(|| "已連線至 Rust Axum 後端 API".to_string());

    let name_ref = use_node_ref();
    let type_ref = use_node_ref();
    let wish_ref = use_node_ref();

    let set_tag = |tag: &'static str| {
        let active_tag = active_tag.clone();
        Callback::from(move |_| active_tag.set(tag.to_string()))
    };

    let on_search = {
        let search_query = search_query.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            search_query.set(input.value());
        })
    };

    let on_paste_change = {
        let paste_text = paste_text.clone();
        Callback::from(move |e: InputEvent| {
            let ta: HtmlTextAreaElement = e.target_unchecked_into();
            paste_text.set(ta.value());
        })
    };

    let on_sync_paste = {
        let props_logs_clone = props.logs.clone();
        let paste_text = paste_text.clone();
        let sync_msg = sync_msg.clone();
        let on_reload = props.on_reload.clone();
        Callback::from(move |_| {
            let raw = (*paste_text).trim().to_string();
            if raw.is_empty() {
                return;
            }
            let lines: Vec<String> = raw.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
            let first = lines.first().cloned().unwrap_or_default();
            let parts: Vec<&str> = first.splitn(2, char::is_whitespace).collect();
            let (version, title) = if parts.len() == 2 && parts[0].starts_with('v') {
                (parts[0].to_string(), parts[1].trim().to_string())
            } else {
                ("v4.7".to_string(), first)
            };
            let items: Vec<String> = lines
                .iter()
                .skip(1)
                .map(|l| l.trim_start_matches(['•', '-', '*', ' ']).to_string())
                .filter(|l| !l.is_empty())
                .collect();

            let paste_text = paste_text.clone();
            let sync_msg = sync_msg.clone();
            let on_reload = on_reload.clone();
            let current_logs_for_paste = props_logs_clone.clone();
            let version_for_paste = version.clone();
            let title_for_paste = title.clone();
            let items_for_paste = if items.is_empty() { vec![title.clone()] } else { items.clone() };
            spawn_local(async move {
                let body = json!({
                    "version": version,
                    "title": title,
                    "items": if items.is_empty() { vec![title.clone()] } else { items },
                    "tag": "gameplay"
                });
                match Request::post("/api/changelog").json(&body) {
                    Ok(req) => match req.send().await {
                        Ok(res) if res.ok() => {
                            paste_text.set(String::new());
                            sync_msg.set("新版本已寫入後端 data/changelog.json！".to_string());
                            on_reload.emit(());
                        }
                        _ => {
                            let mut next_logs = current_logs_for_paste.clone();
                            next_logs.insert(0, ChangelogEntry {
                                version: version_for_paste.clone(),
                                date: "2026-12-05".to_string(),
                                tag: "gameplay".to_string(),
                                title: title_for_paste.clone(),
                                items: items_for_paste.clone(),
                            });
                            save_local_storage("budai_pages_logs", &next_logs);
                            paste_text.set(String::new());
                            sync_msg.set("已於 GitHub Pages 本機模式同步！".to_string());
                            on_reload.emit(());
                        }
                    },
                    Err(_) => sync_msg.set("序列化失敗".to_string()),
                }
            });
        })
    };

    let on_submit_request = {
        let props_reqs_clone = props.requests.clone();
        let name_ref = name_ref.clone();
        let type_ref = type_ref.clone();
        let wish_ref = wish_ref.clone();
        let on_reload = props.on_reload.clone();
        let sync_msg = sync_msg.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let name = name_ref.cast::<HtmlInputElement>().map(|el| el.value()).unwrap_or_default();
            let req_type = type_ref.cast::<HtmlSelectElement>().map(|el| el.value()).unwrap_or_else(|| "新地圖/地標".to_string());
            let text = wish_ref.cast::<HtmlTextAreaElement>().map(|el| el.value()).unwrap_or_default();
            if name.trim().is_empty() || text.trim().is_empty() {
                return;
            }
            let name_el = name_ref.cast::<HtmlInputElement>();
            let wish_el = wish_ref.cast::<HtmlTextAreaElement>();
            let on_reload = on_reload.clone();
            let sync_msg = sync_msg.clone();
            let current_reqs_for_submit = props_reqs_clone.clone();
            spawn_local(async move {
                let body = json!({ "name": name, "req_type": req_type, "text": text });
                let mut saved_api = false;
                if let Ok(req) = Request::post("/api/requests").json(&body) {
                    if let Ok(res) = req.send().await {
                        if res.ok() {
                            saved_api = true;
                            sync_msg.set("許願請求已儲存至後端 data/requests.json！".to_string());
                        }
                    }
                }
                if !saved_api {
                    let mut next_reqs = current_reqs_for_submit;
                    let next_id = next_reqs.iter().map(|r| r.id).max().unwrap_or(0) + 1;
                    next_reqs.insert(0, UpdateRequest {
                        id: next_id,
                        name,
                        req_type,
                        text,
                        votes: 1,
                        created_at: "剛剛".to_string(),
                    });
                    save_local_storage("budai_pages_reqs", &next_reqs);
                    sync_msg.set("已發佈至 GitHub Pages 本機看板！".to_string());
                }
                if let Some(el) = name_el { el.set_value(""); }
                if let Some(el) = wish_el { el.set_value(""); }
                on_reload.emit(());
            });
        })
    };

    let q = (*search_query).trim().to_lowercase();
    let filtered_logs: Vec<_> = props
        .logs
        .iter()
        .filter(|d| *active_tag == "all" || d.tag == *active_tag)
        .filter(|d| {
            q.is_empty()
                || d.version.to_lowercase().contains(&q)
                || d.title.to_lowercase().contains(&q)
                || d.items.iter().any(|i| i.to_lowercase().contains(&q))
        })
        .collect();

    html! {
        <section id="updates" class="mx-auto max-w-7xl px-4 py-16 sm:px-6 lg:px-8">
            <div class="grid gap-10 lg:grid-cols-12">
                <div class="lg:col-span-7 space-y-5">
                    <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-3">
                        <div>
                            <span class="text-xs font-bold uppercase tracking-widest text-gold">{"RUST AXUM BACKEND CHANGELOG"}</span>
                            <h2 class="mt-1 text-3xl font-black text-white">{"遊戲更新日誌"}</h2>
                        </div>
                        <input type="search" oninput={on_search} placeholder="搜尋版本或關鍵字..."
                               class="rounded-xl border border-white/15 bg-black/50 px-3.5 py-2 text-xs text-white placeholder-gray-500 focus:border-gold focus:outline-none sm:w-56" />
                    </div>

                    // Developer Sync Box
                    <div class="glass-card rounded-2xl p-4 border border-harborTeal/30 space-y-2.5">
                        <div class="flex items-center justify-between text-xs">
                            <span class="font-black text-harborTeal">{"開發者同步：貼上遊戲內新版本文字寫入後端"}</span>
                            <span class="font-mono text-gray-400">{&*sync_msg}</span>
                        </div>
                        <textarea rows="2" value={(*paste_text).clone()} oninput={on_paste_change}
                                  placeholder="例：v4.7 新增東石漁人碼頭\n• 開放台 17 線北段與跨海大橋"
                                  class="w-full rounded-xl border border-white/15 bg-black/50 px-3 py-2 text-xs text-white placeholder-gray-500 focus:border-gold focus:outline-none"></textarea>
                        <button type="button" onclick={on_sync_paste}
                                class="rounded-xl bg-gradient-to-r from-gold to-sunset px-4 py-1.5 text-xs font-black text-night hover:brightness-110">
                            {"寫入後端更新日誌"}
                        </button>
                    </div>

                    <div class="flex flex-wrap gap-1.5">
                        <button type="button" onclick={set_tag("all")} class={if *active_tag == "all" { "rounded-lg bg-gold px-3 py-1 text-xs font-black text-night" } else { "rounded-lg bg-white/10 px-3 py-1 text-xs font-bold text-gray-300" }}>{format!("全部 ({})", props.logs.len())}</button>
                        <button type="button" onclick={set_tag("physics")} class={if *active_tag == "physics" { "rounded-lg bg-gold px-3 py-1 text-xs font-black text-night" } else { "rounded-lg bg-white/10 px-3 py-1 text-xs font-bold text-gray-300" }}>{"物理與 AI"}</button>
                        <button type="button" onclick={set_tag("world")} class={if *active_tag == "world" { "rounded-lg bg-gold px-3 py-1 text-xs font-black text-night" } else { "rounded-lg bg-white/10 px-3 py-1 text-xs font-bold text-gray-300" }}>{"地圖與 3A 畫質"}</button>
                        <button type="button" onclick={set_tag("gameplay")} class={if *active_tag == "gameplay" { "rounded-lg bg-gold px-3 py-1 text-xs font-black text-night" } else { "rounded-lg bg-white/10 px-3 py-1 text-xs font-bold text-gray-300" }}>{"任務與連線"}</button>
                        <button type="button" onclick={set_tag("ui")} class={if *active_tag == "ui" { "rounded-lg bg-gold px-3 py-1 text-xs font-black text-night" } else { "rounded-lg bg-white/10 px-3 py-1 text-xs font-bold text-gray-300" }}>{"HUD 與介面"}</button>
                    </div>

                    <div class="space-y-3.5 max-h-[720px] overflow-y-auto pr-1.5">
                        {
                            filtered_logs.into_iter().map(|d| html! {
                                <article class="glass-card rounded-xl p-4 sm:p-5 border border-white/10">
                                    <div class="flex items-center justify-between gap-2 text-xs mb-2">
                                        <span class="font-black text-gold text-sm">{format!("{} {}", d.version, d.title)}</span>
                                        if !d.date.is_empty() {
                                            <span class="shrink-0 font-mono text-gray-400">{&d.date}</span>
                                        }
                                    </div>
                                    <ul class="space-y-1.5 text-xs sm:text-sm text-gray-300 leading-relaxed">
                                        { for d.items.iter().map(|line| html! {
                                            <li class="flex items-start gap-2">
                                                <span class="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-gold"></span>
                                                <span>{line}</span>
                                            </li>
                                        }) }
                                    </ul>
                                </article>
                            }).collect::<Html>()
                        }
                    </div>
                </div>

                <div class="lg:col-span-5 space-y-6">
                    <div class="glass-card neon-border rounded-2xl p-6">
                        <h3 class="text-xl font-black text-white">{"請求遊戲更新 • 後端即時許願池"}</h3>
                        <p class="mt-1.5 text-sm text-gray-300">{"自由輸入你的建議，送出後由 Axum 後端持久化儲存至看板。"}</p>

                        <form onsubmit={on_submit_request} class="mt-4 space-y-3.5">
                            <div class="grid gap-3 sm:grid-cols-2">
                                <input ref={name_ref} type="text" required=true placeholder="玩家暱稱"
                                       class="w-full rounded-xl border border-white/15 bg-black/40 px-3.5 py-2 text-sm text-white placeholder-gray-500 focus:border-harborTeal focus:outline-none" />
                                <select ref={type_ref} class="w-full rounded-xl border border-white/15 bg-black/40 px-3.5 py-2 text-sm text-white focus:border-harborTeal focus:outline-none">
                                    <option value="新地圖/地標">{"新地圖 / 地標"}</option>
                                    <option value="新載具/物理">{"新載具 / 物理"}</option>
                                    <option value="任務/多人玩法">{"任務 / 多人玩法"}</option>
                                    <option value="UI/效能優化">{"UI / 效能優化"}</option>
                                </select>
                            </div>
                            <textarea ref={wish_ref} rows="3" required=true placeholder="自由輸入你想新增或修改的功能..."
                                      class="w-full rounded-xl border border-white/15 bg-black/40 px-3.5 py-2.5 text-sm text-white placeholder-gray-500 focus:border-harborTeal focus:outline-none"></textarea>
                            <button type="submit" class="w-full rounded-xl bg-gradient-to-r from-sunset to-neonPink py-2.5 text-sm font-black text-white shadow-lg hover:brightness-110 transition">
                                {"發佈更新請求到後端看板"}
                            </button>
                        </form>
                    </div>

                    <div class="glass-card rounded-2xl p-5">
                        <div class="flex items-center justify-between mb-3">
                            <h4 class="text-sm font-black text-white">{"即時玩家請求更新看板"}</h4>
                            <span class="rounded-full bg-harborTeal/20 px-2.5 py-0.5 text-xs font-bold text-harborTeal">{format!("{} 則許願", props.requests.len())}</span>
                        </div>
                        <div class="space-y-2.5 max-h-80 overflow-y-auto pr-1">
                            {
                                props.requests.iter().map(|req| {
                                    let id = req.id;
                                    let on_reload = props.on_reload.clone();
                                    let reqs_for_up = props.requests.clone();
                                    let upvote = Callback::from(move |_| {
                                        let on_reload = on_reload.clone();
                                        let mut next_reqs = reqs_for_up.clone();
                                        spawn_local(async move {
                                            let mut ok_api = false;
                                            if let Ok(r) = Request::post(&format!("/api/requests/{}/upvote", id)).send().await {
                                                if r.ok() {
                                                    ok_api = true;
                                                }
                                            }
                                            if !ok_api {
                                                if let Some(item) = next_reqs.iter_mut().find(|r| r.id == id) {
                                                    item.votes += 1;
                                                }
                                                save_local_storage("budai_pages_reqs", &next_reqs);
                                            }
                                            on_reload.emit(());
                                        });
                                    });
                                    html! {
                                        <div class="rounded-xl border border-white/10 bg-black/40 p-3.5 flex items-start justify-between gap-3">
                                            <div class="min-w-0 flex-1">
                                                <div class="flex flex-wrap items-center gap-2 text-xs mb-1">
                                                    <span class="font-bold text-white">{&req.name}</span>
                                                    <span class="rounded bg-sunset/20 px-2 py-0.5 text-[10px] font-bold text-sunset">{&req.req_type}</span>
                                                    <span class="text-gray-500">{&req.created_at}</span>
                                                </div>
                                                <p class="text-sm text-gray-200 break-words">{&req.text}</p>
                                            </div>
                                            <button type="button" onclick={upvote}
                                                    class="shrink-0 flex flex-col items-center justify-center rounded-lg border border-harborTeal/30 bg-harborTeal/10 px-2.5 py-1.5 text-xs font-bold text-harborTeal hover:bg-harborTeal hover:text-night transition">
                                                <span>{"▲"}</span>
                                                <span>{req.votes}</span>
                                            </button>
                                        </div>
                                    }
                                }).collect::<Html>()
                            }
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
