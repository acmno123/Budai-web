mod components;
mod data;
mod models;

use components::{
    cockpit::CockpitSimulator,
    features::Features,
    hero::Hero,
    map_section::MapSection,
    navbar::Navbar,
    updates::UpdatesSection,
};
use gloo_net::http::Request;
use models::{ChangelogEntry, UpdateRequest};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

fn load_local_storage<T: for<'de> serde::Deserialize<'de>>(key: &str) -> Option<T> {
    let win = web_sys::window()?;
    let storage = win.local_storage().ok()??;
    let raw = storage.get_item(key).ok()??;
    serde_json::from_str(&raw).ok()
}

#[function_component(App)]
fn app() -> Html {
    let logs = use_state(Vec::<ChangelogEntry>::new);
    let requests = use_state(Vec::<UpdateRequest>::new);
    let cutscene_open = use_state(|| false);
    let reload_tick = use_state(|| 0_u32);

    {
        let logs = logs.clone();
        let requests = requests.clone();
        use_effect_with(*reload_tick, move |_| {
            spawn_local(async move {
                // 1) Try Axum backend first; fallback to static data/changelog.json for GitHub Pages
                let mut loaded_logs: Option<Vec<ChangelogEntry>> = None;
                if let Ok(res) = Request::get("/api/changelog").send().await {
                    if res.ok() {
                        if let Ok(data) = res.json::<Vec<ChangelogEntry>>().await {
                            loaded_logs = Some(data);
                        }
                    }
                }
                if loaded_logs.is_none() {
                    if let Some(local) = load_local_storage::<Vec<ChangelogEntry>>("budai_pages_logs") {
                        loaded_logs = Some(local);
                    } else if let Ok(res) = Request::get("data/changelog.json").send().await {
                        if res.ok() {
                            if let Ok(data) = res.json::<Vec<ChangelogEntry>>().await {
                                loaded_logs = Some(data);
                            }
                        }
                    }
                }
                if let Some(d) = loaded_logs {
                    logs.set(d);
                }

                // 2) Try Axum backend first; fallback to localStorage / data/requests.json for GitHub Pages
                let mut loaded_reqs: Option<Vec<UpdateRequest>> = None;
                if let Ok(res) = Request::get("/api/requests").send().await {
                    if res.ok() {
                        if let Ok(data) = res.json::<Vec<UpdateRequest>>().await {
                            loaded_reqs = Some(data);
                        }
                    }
                }
                if loaded_reqs.is_none() {
                    if let Some(local) = load_local_storage::<Vec<UpdateRequest>>("budai_pages_reqs") {
                        loaded_reqs = Some(local);
                    } else if let Ok(res) = Request::get("data/requests.json").send().await {
                        if res.ok() {
                            if let Ok(data) = res.json::<Vec<UpdateRequest>>().await {
                                loaded_reqs = Some(data);
                            }
                        }
                    }
                }
                if let Some(r) = loaded_reqs {
                    requests.set(r);
                }
            });
            || ()
        });
    }

    let latest_version: AttrValue = logs
        .first()
        .map(|l| l.version.clone())
        .unwrap_or_else(|| "v4.6".to_string())
        .into();

    let trigger_reload = {
        let reload_tick = reload_tick.clone();
        Callback::from(move |_| reload_tick.set(*reload_tick + 1))
    };

    let open_cutscene = {
        let cutscene_open = cutscene_open.clone();
        Callback::from(move |_| cutscene_open.set(true))
    };
    let close_cutscene = {
        let cutscene_open = cutscene_open.clone();
        Callback::from(move |_| cutscene_open.set(false))
    };

    html! {
        <div class="min-h-screen flex flex-col bg-night text-gray-100">
            <Navbar latest_version={latest_version.clone()} />

            if *cutscene_open {
                <div class="fixed inset-0 z-50 flex flex-col justify-between bg-black/95">
                    <div class="h-16 bg-black border-b border-white/10 flex items-center justify-between px-6">
                        <span class="font-mono text-xs text-gold tracking-widest">{"2.35:1 CINEMATIC CUTSCENE • CHAPTER 01"}</span>
                        <button type="button" onclick={close_cutscene.clone()} class="rounded-lg border border-white/25 bg-white/10 px-3 py-1 text-xs font-bold text-white hover:bg-white/20">{"跳過過場"}</button>
                    </div>
                    <div class="relative flex-1 flex items-center justify-center overflow-hidden px-6">
                        <img src="assets/hero-harbor.jpg" alt="過場畫面" class="absolute inset-0 h-full w-full object-cover opacity-45" />
                        <div class="relative z-10 max-w-2xl text-center space-y-4">
                            <span class="inline-block rounded-full bg-sunset/25 border border-sunset/50 px-3 py-1 text-xs font-bold text-sunset">{"主線任務：布袋港的黃昏交易"}</span>
                            <h3 class="text-3xl font-black text-white gta-stroke">{"阿海 & 小嵐"}</h3>
                            <p class="text-base sm:text-xl text-white bg-black/75 px-6 py-3 rounded-xl border border-white/15">
                                {"「趕在 22:00 閃黃燈前把鮮蚵包裹送到高跟鞋教堂，我們就能買下台 61 線那台西濱 GT！」"}
                            </p>
                        </div>
                    </div>
                    <div class="h-16 bg-black border-t border-white/10 flex items-center justify-center">
                        <span class="text-xs text-gray-400 font-mono">{"任務倒數計時已自動暫停 • 多機位運鏡模式"}</span>
                    </div>
                </div>
            }

            <main class="flex-1">
                <Hero latest_version={latest_version.clone()} on_open_cutscene={open_cutscene} />
                <Features />
                <MapSection />
                <CockpitSimulator />
                <UpdatesSection logs={(*logs).clone()} requests={(*requests).clone()} on_reload={trigger_reload} />
            </main>

            <footer class="border-t border-white/10 bg-night py-8 text-center text-xs text-gray-500">
                <div class="mx-auto max-w-7xl px-4 flex flex-col sm:flex-row items-center justify-between gap-3">
                    <p>{"© 2026 布袋風雲 BUDAI COAST (Rust Axum + Yew WASM) • "}
                        <a href="https://budai-gta.ai.studio" target="_blank" rel="noopener noreferrer" class="text-harborTeal hover:underline">{"budai-gta.ai.studio"}</a>
                    </p>
                    <a href="#top" class="hover:text-harborTeal">{"回到頂部"}</a>
                </div>
            </footer>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
