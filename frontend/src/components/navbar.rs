use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NavbarProps {
    pub latest_version: AttrValue,
}

#[function_component(Navbar)]
pub fn navbar(props: &NavbarProps) -> Html {
    let menu_open = use_state(|| false);
    let toggle = {
        let menu_open = menu_open.clone();
        Callback::from(move |_| menu_open.set(!*menu_open))
    };

    html! {
        <header class="sticky top-0 z-40 border-b border-white/10 bg-night/90 backdrop-blur-md">
            <div class="mx-auto flex max-w-7xl items-center justify-between px-4 py-3 sm:px-6 lg:px-8">
                <a href="#top" class="flex items-center gap-2.5 group">
                    <span class="flex h-9 w-9 items-center justify-center rounded-lg bg-gradient-to-br from-sunset to-neonPink font-display text-xl tracking-wider text-white shadow-lg">{"BG"}</span>
                    <div class="leading-tight">
                        <span class="block font-display text-xl tracking-widest text-white group-hover:text-harborTeal transition-colors">{"BUDAI COAST"}</span>
                        <span class="block text-[10px] font-bold tracking-widest text-gold">{"布袋風雲 · Rust 全端官網"}</span>
                    </div>
                </a>

                <nav class="hidden lg:flex items-center gap-5 text-sm font-medium text-gray-300">
                    <a href="#features" class="hover:text-harborTeal transition-colors">{"玩法與內容"}</a>
                    <a href="#map" class="hover:text-harborTeal transition-colors">{"1:1 海岸據點"}</a>
                    <a href="#cockpit" class="hover:text-harborTeal transition-colors">{"駕駛艙模擬"}</a>
                    <a href="#updates" class="hover:text-gold transition-colors font-bold text-gold/90">
                        {format!("{} 更新日誌", props.latest_version)}
                    </a>
                </nav>

                <div class="flex items-center gap-2.5">
                    <a href="https://budai-gta.ai.studio" target="_blank" rel="noopener noreferrer"
                       class="hidden sm:inline-flex items-center gap-1.5 rounded-lg bg-gradient-to-r from-sunset to-neonPink px-4 py-2 text-sm font-black text-white shadow-lg hover:brightness-110 transition">
                        <span>{"進入布袋鎮遊玩"}</span>
                    </a>
                    <button type="button" onclick={toggle} aria-label="開啟選單"
                            class="lg:hidden rounded-lg border border-white/15 px-3 py-2 text-xs font-bold text-gray-300 hover:bg-white/10">
                        {"選單"}
                    </button>
                </div>
            </div>

            if *menu_open {
                <div class="border-t border-white/10 bg-panel px-4 py-3 lg:hidden flex flex-col gap-2 text-sm">
                    <a href="https://budai-gta.ai.studio" target="_blank" rel="noopener noreferrer"
                       class="rounded-lg bg-gradient-to-r from-sunset to-neonPink px-3 py-2 text-center font-black text-white">
                        {"進入正式版 (budai-gta.ai.studio)"}
                    </a>
                    <a href="#features" class="rounded-lg px-3 py-2 text-gray-200 hover:bg-white/10">{"玩法與內容"}</a>
                    <a href="#map" class="rounded-lg px-3 py-2 text-gray-200 hover:bg-white/10">{"1:1 海岸據點"}</a>
                    <a href="#cockpit" class="rounded-lg px-3 py-2 text-gray-200 hover:bg-white/10">{"駕駛艙模擬"}</a>
                    <a href="#updates" class="rounded-lg px-3 py-2 text-gold font-bold hover:bg-white/10">{"更新日誌 & 請求更新"}</a>
                </div>
            }
        </header>
    }
}
