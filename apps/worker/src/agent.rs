use crate::reddit::PostData;
use rig::agent::Agent;
use rig::completion::{CompletionModel, Prompt};

pub async fn create_summary_for_post<T: CompletionModel>(
    post: &PostData,
    client: &Agent<T>,
) -> anyhow::Result<String> {
    log::info!("Creating summary for post: {}", post.title);
    let result = client
        .prompt(format!(
            "Post Title: {post_title}
Post Body: {post_content}

====== TOP 25 COMMENTS ======
{comments}
",
            post_title = post.title,
            post_content = post.content,
            comments = post
                .selected_comments
                .iter()
                .map(|c| format!("COMMENT: {}", c.content))
                .collect::<Vec<String>>()
                .join("\n")
        ))
        .await?;

    Ok(result)
}
