#[path = "../.zyvor/generated/mod.rs"]
mod generated;

use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
};
use generated::{
    CommentModel, Post, PostCreate, PostModel, Tag, TagCreate, TagModel, User, UserCreate,
    UserModel, UserProfileModel, UserUpdate,
};
use serde::Serialize;
use sqlx::{PgPool, types::chrono};
use zyvor::Entity;

use crate::generated::{Comment, CommentCreate, UserProfile, UserProfileCreate};

// ==================== APP STATE ====================

#[derive(Clone)]
struct AppState {
    db: PgPool,
}

// ==================== RESPONSE DTOs ====================

#[derive(Serialize)]
struct UserResponse {
    id: i32,
    name: String,
    email: String,
    age: i32,
    bio: Option<String>,
    created_at: zyvor::DateTime,
}

impl From<&UserModel> for UserResponse {
    fn from(user: &UserModel) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            age: user.age,
            bio: user.bio.clone(),
            created_at: user.created_at,
        }
    }
}

#[derive(Serialize)]
struct PostResponse {
    id: i32,
    title: String,
    content: Option<String>,
    published: bool,
    view_count: i32,
    user_id: i32,
    created_at: zyvor::DateTime,
}

impl From<&PostModel> for PostResponse {
    fn from(post: &PostModel) -> Self {
        Self {
            id: post.id,
            title: post.title.clone(),
            content: post.content.clone(),
            published: post.published,
            view_count: post.view_count,
            user_id: post.user_id,
            created_at: post.created_at,
        }
    }
}

#[derive(Serialize)]
struct CommentResponse {
    id: i32,
    body: String,
    post_id: i32,
    author_id: i32,
}

impl From<&CommentModel> for CommentResponse {
    fn from(comment: &CommentModel) -> Self {
        Self {
            id: comment.id,
            body: comment.body.clone(),
            post_id: comment.post_id,
            author_id: comment.author_id,
        }
    }
}

#[derive(Serialize)]
struct ProfileResponse {
    id: i32,
    user_id: i32,
    avatar: Option<String>,
    website: Option<String>,
}

impl From<&UserProfileModel> for ProfileResponse {
    fn from(profile: &UserProfileModel) -> Self {
        Self {
            id: profile.id,
            user_id: profile.user_id,
            avatar: profile.avatar.clone(),
            website: profile.website.clone(),
        }
    }
}

#[derive(Serialize)]
struct TagWithPostsResponse {
    id: i32,
    name: String,
    posts: Vec<PostResponse>,
}

#[derive(Serialize)]
struct UserWithPostsResponse {
    #[serde(flatten)]
    user: UserResponse,
    posts: Vec<PostResponse>,
}

#[derive(Serialize)]
struct PostWithCommentsResponse {
    #[serde(flatten)]
    post: PostResponse,
    comments: Vec<CommentResponse>,
}

#[derive(Serialize)]
struct UserWithNestedRelationsResponse {
    #[serde(flatten)]
    user: UserResponse,
    posts: Vec<PostWithCommentsResponse>,
}

#[derive(Serialize)]
struct UserWithProfileResponse {
    #[serde(flatten)]
    user: UserResponse,
    profile: Option<ProfileResponse>,
}

#[derive(Serialize)]
struct PostWithUserResponse {
    #[serde(flatten)]
    post: PostResponse,
    user: Option<UserResponse>,
}

// ==================== ERROR HELPER ====================

fn db_err(e: impl std::fmt::Debug + std::fmt::Display, context: &str) -> StatusCode {
    let err_str = format!("{e:?}");
    eprintln!("❌ [{context}] DB Error: {err_str}");

    if err_str.contains("23505") || err_str.contains("unique") || err_str.contains("duplicate") {
        return StatusCode::CONFLICT;
    }
    if err_str.contains("23503") || err_str.contains("foreign key") {
        return StatusCode::BAD_REQUEST;
    }
    StatusCode::INTERNAL_SERVER_ERROR
}

// ==================== USER CRUD ====================

async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<UserModel>>, StatusCode> {
    let users = User::find()
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "list_users"))?;
    Ok(Json(users))
}

async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<UserModel>, StatusCode> {
    let users = User::find()
        .where_(User::id.eq(id))
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "get_user"))?;

    users
        .into_iter()
        .next()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn create_user(
    State(state): State<AppState>,
    Json(input): Json<UserCreate>,
) -> Result<(StatusCode, Json<UserModel>), StatusCode> {
    let user = User::create(&state.db, input)
        .await
        .map_err(|e| db_err(e, "create_user"))?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(input): Json<UserUpdate>,
) -> Result<Json<UserModel>, StatusCode> {
    let user = User::update(&state.db, id, input)
        .await
        .map_err(|e| db_err(e, "update_user"))?;
    Ok(Json(user))
}

async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    let affected = User::delete(&state.db, id)
        .await
        .map_err(|e| db_err(e, "delete_user"))?;

    if affected > 0 {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

// ==================== POST CRUD ====================

async fn list_posts(State(state): State<AppState>) -> Result<Json<Vec<PostModel>>, StatusCode> {
    let posts = Post::find()
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "list_posts"))?;
    Ok(Json(posts))
}

async fn create_post(
    State(state): State<AppState>,
    Json(input): Json<PostCreate>,
) -> Result<(StatusCode, Json<PostModel>), StatusCode> {
    let post = Post::create(&state.db, input)
        .await
        .map_err(|e| db_err(e, "create_post"))?;
    Ok((StatusCode::CREATED, Json(post)))
}

// ==================== EAGER LOADING ====================

async fn list_users_with_posts(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserWithPostsResponse>>, StatusCode> {
    let users = User::find()
        .with(User::posts)
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "users_with_posts"))?;

    let response = users
        .iter()
        .map(|user| UserWithPostsResponse {
            user: UserResponse::from(user),
            posts: user.posts.iter().map(PostResponse::from).collect(),
        })
        .collect();

    Ok(Json(response))
}

async fn list_users_with_profile(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserWithProfileResponse>>, StatusCode> {
    let users = User::find()
        .with(User::profile)
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "users_with_profile"))?;

    let response = users
        .iter()
        .map(|user| UserWithProfileResponse {
            user: UserResponse::from(user),
            profile: user.profile.as_deref().map(ProfileResponse::from),
        })
        .collect();

    Ok(Json(response))
}

async fn list_posts_with_user(
    State(state): State<AppState>,
) -> Result<Json<Vec<PostWithUserResponse>>, StatusCode> {
    let posts = Post::find()
        .with(Post::user)
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "posts_with_user"))?;

    let response = posts
        .iter()
        .map(|post| PostWithUserResponse {
            post: PostResponse::from(post),
            user: post.user.as_deref().map(UserResponse::from),
        })
        .collect();

    Ok(Json(response))
}

async fn list_users_with_nested(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserWithNestedRelationsResponse>>, StatusCode> {
    let users = User::find()
        .with_nested(User::posts, |q| q.with(Post::comments))
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "users_nested"))?;

    let response = users
        .iter()
        .map(|user| UserWithNestedRelationsResponse {
            user: UserResponse::from(user),
            posts: user
                .posts
                .iter()
                .map(|post| PostWithCommentsResponse {
                    post: PostResponse::from(post),
                    comments: post.comments.iter().map(CommentResponse::from).collect(),
                })
                .collect(),
        })
        .collect();

    Ok(Json(response))
}

async fn list_tags_with_posts(
    State(state): State<AppState>,
) -> Result<Json<Vec<TagWithPostsResponse>>, StatusCode> {
    let tags = Tag::find()
        .with(Tag::posts)
        .all(&state.db)
        .await
        .map_err(|e| db_err(e, "tags_with_posts"))?;

    let response = tags
        .iter()
        .map(|tag| TagWithPostsResponse {
            id: tag.id,
            name: tag.name.clone(),
            posts: tag
                .posts
                .iter()
                .map(|p| PostResponse::from(p.as_ref()))
                .collect(),
        })
        .collect();

    Ok(Json(response))
}

// ==================== SEED ====================
async fn seed_data(State(state): State<AppState>) -> Result<Json<serde_json::Value>, StatusCode> {
    // 1. User
    let user = User::create(
        &state.db,
        UserCreate {
            name: "Ali Khan".to_string(),
            email: format!("ali_{}@test.com", chrono::Utc::now().timestamp()),
            age: 28,
            bio: Some("Rust developer".to_string()),
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_user"))?;

    // 2. Profile (1:1)
    let profile = UserProfile::create(
        &state.db,
        UserProfileCreate {
            user_id: user.id,
            avatar: Some("https://i.pravatar.cc/150?u=ali".to_string()),
            website: Some("https://zyvor.dev".to_string()),
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_profile"))?;

    // 3. Posts
    let post1 = Post::create(
        &state.db,
        PostCreate {
            title: "Zyvor Guide".to_string(),
            content: Some("Complete guide".to_string()),
            published: true,
            view_count: 150,
            user_id: user.id,
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_post1"))?;

    let post2 = Post::create(
        &state.db,
        PostCreate {
            title: "Axum Integration".to_string(),
            content: Some("How to integrate".to_string()),
            published: true,
            view_count: 89,
            user_id: user.id,
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_post2"))?;

    // 4. Comments (1:N under Post)
    let comment1 = Comment::create(
        &state.db,
        CommentCreate {
            body: "Great article!".to_string(),
            post_id: post1.id,
            author_id: user.id,
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_comment1"))?;

    let comment2 = Comment::create(
        &state.db,
        CommentCreate {
            body: "Very helpful.".to_string(),
            post_id: post1.id,
            author_id: user.id,
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_comment2"))?;

    let comment3 = Comment::create(
        &state.db,
        CommentCreate {
            body: "Nice integration guide.".to_string(),
            post_id: post2.id,
            author_id: user.id,
        },
    )
    .await
    .map_err(|e| db_err(e, "seed_comment3"))?;

    // 5. Tags
    let tag1 = find_or_create_tag(&state.db, "Rust").await?;
    let tag2 = find_or_create_tag(&state.db, "ORM").await?;

    // 6. Pivot
    sqlx::query(
        "INSERT INTO post_tags (post_id, tag_id) VALUES ($1,$2),($3,$4),($5,$6) ON CONFLICT DO NOTHING"
    )
    .bind(post1.id).bind(tag1.id)
    .bind(post1.id).bind(tag2.id)
    .bind(post2.id).bind(tag1.id)
    .execute(&state.db)
    .await
    .map_err(|e| db_err(e, "seed_pivot"))?;

    Ok(Json(serde_json::json!({
        "message": "Seed complete!",
        "user_id": user.id,
        "profile_id": profile.id,
        "post_ids": [post1.id, post2.id],
        "comment_ids": [comment1.id, comment2.id, comment3.id],
        "tag_ids": [tag1.id, tag2.id]
    })))
}
// ✅ Helper add karo
async fn find_or_create_tag(db: &PgPool, name: &str) -> Result<TagModel, StatusCode> {
    let existing = Tag::find()
        .where_(Tag::name.eq(name))
        .all(db)
        .await
        .map_err(|e| db_err(e, "find_tag"))?;

    if let Some(tag) = existing.into_iter().next() {
        return Ok(tag);
    }

    Tag::create(
        db,
        TagCreate {
            name: name.to_string(),
        },
    )
    .await
    .map_err(|e| db_err(e, "create_tag"))
}

// ==================== MAIN ====================

fn get_database_url() -> String {
    std::fs::read_to_string(".zyvor/.env")
        .ok()
        .and_then(|content| {
            content.lines().find_map(|line| {
                line.trim()
                    .strip_prefix("DATABASE_URL=")
                    .map(|v| v.trim().trim_matches('"').to_string())
            })
        })
        .or_else(|| std::env::var("DATABASE_URL").ok())
        .expect("DATABASE_URL not found in .zyvor/.env or environment")
}

#[tokio::main]
async fn main() {
    let db_url = get_database_url();
    println!("🔗 Connecting to database...");

    let pool = PgPool::connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    println!("✅ Database connected!");

    let state = AppState { db: pool };

    let app = Router::new()
        // User CRUD
        .route("/users", get(list_users).post(create_user))
        .route(
            "/users/{id}",
            get(get_user).put(update_user).delete(delete_user),
        )
        // Post CRUD
        .route("/posts", get(list_posts).post(create_post))
        // Eager Loading
        .route("/users/with-posts", get(list_users_with_posts))
        .route("/users/with-profile", get(list_users_with_profile))
        .route("/users/with-nested", get(list_users_with_nested))
        .route("/posts/with-user", get(list_posts_with_user))
        .route("/tags/with-posts", get(list_tags_with_posts))
        // Seed
        .route("/seed", get(seed_data))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind");

    println!("\n🚀 Zyvor Axum Demo Server");
    println!("📡 http://localhost:3000\n");
    println!("Endpoints:");
    println!("  GET  /seed              → Seed test data");
    println!("  GET  /users             → List all users");
    println!("  POST /users             → Create user");
    println!("  GET  /users/{{id}}        → Get user by ID");
    println!("  PUT  /users/{{id}}        → Update user");
    println!("  DELETE /users/{{id}}      → Delete user");
    println!("  GET  /posts             → List all posts");
    println!("  POST /posts             → Create post");
    println!("  GET  /users/with-posts  → Users + Posts (1:N)");
    println!("  GET  /users/with-profile→ Users + Profile (1:1)");
    println!("  GET  /users/with-nested → Users + Posts + Comments (nested)");
    println!("  GET  /posts/with-user   → Posts + User (N:1)");
    println!("  GET  /tags/with-posts   → Tags + Posts (M:M)\n");

    axum::serve(listener, app).await.expect("Server failed");
}
