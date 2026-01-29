use leptos::prelude::*;

use crate::common::models::Post;
use crate::components::ui::post_card::PostCard;

const LOGO_SRC: &str = "/icons/logo.png";

async fn fetch_posts() -> Result<Vec<Post>, String> {
    let response = reqwest::get("https://jsonplaceholder.typicode.com/posts")
        .await
        .map_err(|e| format!("Failed to fetch posts: {}", e))?;
    
    let posts = response
        .json::<Vec<Post>>()
        .await
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;
    
    Ok(posts)
}

#[component]
pub fn HomePage() -> impl IntoView {
    let posts = LocalResource::new(|| async { fetch_posts().await });

    view! {
        <div class="flex flex-col px-6 py-8 h-full">
            <div class="flex flex-col items-center text-center mb-8">
                <img src=LOGO_SRC alt="Rust-UI Logo" class="mb-4 rounded-2xl size-16" />
                <h1 class="text-2xl font-bold tracking-tight">"Rust/UI Stack"</h1>
                <p class="mt-2 max-w-xs text-muted-foreground text-sm">
                    "Build cross-platform apps with Rust. By Rustify.rs Bootcamp, powered by "
                    <a
                        href="https://www.rust-ui.com"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="underline text-primary underline-offset-4 hover:text-primary/80"
                    >
                        "Rust/UI"
                    </a> "."
                </p>
            </div>

            <div class="flex-1 overflow-y-auto">
                <h2 class="text-xl font-semibold mb-4">"Sample Posts"</h2>
                <Suspense fallback=move || {
                    view! { <p class="text-muted-foreground">"Loading posts..."</p> }
                }>
                    {move || {
                        posts
                            .get()
                            .map(|result| match result {
                                Ok(posts_data) => {
                                    view! {
                                        <div class="space-y-4">
                                            {posts_data
                                                .into_iter()
                                                .take(10)
                                                .map(|post| {
                                                    view! { <PostCard post=post /> }
                                                })
                                                .collect_view()}
                                        </div>
                                    }
                                        .into_any()
                                }
                                Err(err) => {
                                    view! {
                                        <div class="p-4 border border-destructive/50 rounded-lg bg-destructive/10">
                                            <p class="text-destructive font-semibold">"Error loading posts"</p>
                                            <p class="text-sm text-destructive/80 mt-1">{err}</p>
                                        </div>
                                    }
                                        .into_any()
                                }
                            })
                    }}

                </Suspense>
            </div>
        </div>
    }
}

