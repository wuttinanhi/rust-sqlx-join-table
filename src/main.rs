use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::FromRow;

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Post {
    pub id: i32,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    pub comments: Vec<Comment>,
}

#[derive(Debug, FromRow, sqlx::Type, Serialize, Deserialize)]
pub struct Comment {
    pub id: i32,
    pub post_id: i32,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Rust SQLx Join Table Test");

    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // create post
    let post =
        sqlx::query_as::<_, Post>("INSERT INTO posts (title, content) VALUES ($1, $2) RETURNING *")
            .bind("First Post")
            .bind("This is the content of the first post.")
            .fetch_one(&pool)
            .await?;

    // create comments
    for i in 1..=3 {
        let comment_content = format!("This is comment number {} of post {}", i, post.id);
        let _comment = sqlx::query_as::<_, Comment>(
            "INSERT INTO comments (post_id, content) VALUES ($1, $2) RETURNING *",
        )
        .bind(post.id)
        .bind(comment_content)
        .fetch_one(&pool)
        .await?;
    }

    // join posts and comments
    let joined_post = sqlx::query_as::<_, Post>(
        r#"
        SELECT
            P.id, P.title, P.content, P.created_at, P.updated_at,
            COALESCE(NULLIF(ARRAY_AGG((C.*)), '{NULL}'), '{}') AS "comments"
        FROM posts P
        LEFT JOIN comments C ON P.id = C.post_id
        WHERE P.id = $1
        GROUP BY P.id
        "#,
    )
    .bind(post.id)
    .fetch_one(&pool)
    .await?;

    dbg!(&joined_post);

    Ok(())
}
