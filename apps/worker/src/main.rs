mod agent;
mod config;
mod reddit;

use futures::future::{try_join_all};
use rig::client::{CompletionClient, Nothing};
use rig::providers::ollama;
use sqlx::postgres::PgPoolOptions;


const PROMPT: &str = "Role: You are a Technical Intelligence Analyst specializing in AI, Software Engineering, and Tech Trends. Your goal is to distill high-signal information from Reddit discussions.

Task: Analyze the provided Reddit Post (Title and Body) along with the top 25 comments. Extract and categorize critical information while ignoring fluff, memes, and repetitive low-value banter.

Focus Areas:

    New AI Models/Research: Any mentions of LLMs, image generators, or specific model versions (e.g., \"GPT-4o mini,\" \"Llama 3.1,\" \"Flux.1\").

    Tools & Libraries: Updated software, new GitHub repositories, APIs, or developer tools.

    Upcoming Announcements: Mentions of release dates, dev days, or leaked information.

    Community Consensus: Brief insight into whether the community is excited, skeptical, or if they’ve identified specific bugs/limitations.

    \"Hidden Gems\": Valuable technical tips or alternative tools mentioned in the comments that weren't in the original post.

Output Format:

    TL;DR: (Max 2 sentences explaining the main event/topic).

    New Models & Tools: (Bullet points with names in bold and a brief description of what they do).

    Key Announcements/Dates: (List any upcoming events or deadlines).

    Technical Insights/Caveats: (Critical pros/cons or implementation tips found in the comments).

    Source Links: (List any URLs mentioned in the post or comments).";

struct PostSummary {
    id: String,
    title: String,
    summary: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let settings = config::get_settings()?;

    let _pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(settings.database_url.as_str())
        .await?;

    let _ollama = ollama::Client::new(Nothing)?;
    let client = _ollama
        .agent(settings.openai_model)
        .preamble(PROMPT)
        .build();

    let posts = reddit::get_subreddit_latest_posts("LocalLLaMA").await?;

    let summaries = try_join_all(posts.iter().map(|p| async {
        let summary = agent::create_summary_for_post(p, &client).await?;
        Ok::<PostSummary, anyhow::Error>(PostSummary {
            id: p.id.clone(),
            title: p.title.clone(),
            summary,
        })
    }))
    .await?;

    for summary in summaries {
        println!("Post: {}", summary.title);
        println!("Summary: {}", summary.summary);
        println!("---")
    }

    Ok(())
}
