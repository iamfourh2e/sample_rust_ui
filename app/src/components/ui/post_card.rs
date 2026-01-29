use leptos::prelude::*;
use crate::common::models::Post;

#[component]
pub fn PostCard(
    /// The post data to display
    post: Post,
    /// Optional additional CSS classes
    #[prop(optional)]
    class: String,
) -> impl IntoView {
    view! {
        <div class=format!("p-4 border border-border rounded-lg bg-card hover:bg-accent/50 transition-colors {}", class)>
            <h3 class="font-semibold text-lg capitalize mb-2">
                {post.title}
            </h3>
            <p class="text-sm text-muted-foreground line-clamp-3">
                {post.body}
            </p>
            <div class="mt-2 text-xs text-muted-foreground">
                "Post #" {post.id} " • User " {post.user_id}
            </div>
        </div>
    }
}
