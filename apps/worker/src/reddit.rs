use roux::Subreddit;

pub struct PostComment {
    pub content: String,
}

pub struct PostData {
    pub title: String,
    pub id: String,
    pub subreddit: String,
    pub content: String,
    pub selected_comments: Vec<PostComment>,
}

pub async fn get_subreddit_latest_posts(subreddit: &str) -> Result<Vec<PostData>, anyhow::Error> {
    let subreddit = Subreddit::new(subreddit);
    log::info!("Getting latest posts from {}", subreddit.name);
    let hot = subreddit.hot(25, None).await?;
    let mut posts = hot
        .data
        .children
        .into_iter()
        .map(|post| PostData {
            title: post.data.title,
            id: post.data.id,
            subreddit: post.data.subreddit,
            content: post.data.selftext,
            selected_comments: vec![],
        })
        .collect::<Vec<PostData>>();

    log::info!("Getting comments for {} posts", posts.len());
    for post in posts.iter_mut() {
        let comments = subreddit
            .article_comments(post.id.as_str(), Some(1), Some(25))
            .await?;
        post.selected_comments = comments
            .data
            .children
            .into_iter()
            .filter_map(|comment| comment.data.body.map(|d| PostComment { content: d }))
            .collect();
    }

    log::info!("Finished processing {} posts", posts.len());
    Ok(posts)
}
