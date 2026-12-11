use crate::prelude::*;
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct CommentDraft {
  pub value: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Draft {
  Edit,
  Reply,
  Post,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentDraftKey {
  pub comment_id: i32,
  pub draft: Draft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollPositionKey {
  pub path: String,
  pub query: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GetCacheKey<Form> {
  pub form: Form,
  pub auth: Option<String>,
  pub instance: Option<String>,
  pub ban: bool,
}

impl<Form> GetCacheKey<Form> {
  pub fn new(form: Form, auth: Option<String>, instance: Option<String>) -> Self {
    Self { form, auth, instance, ban: false }
  }
}

impl<Form: Serialize> Store for GetCacheKey<Form> {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for ScrollPositionKey {
  fn store_name(&self) -> &'static str {
    "scroll_positions"
  }
}

impl Store for i32 {
  fn store_name(&self) -> &'static str {
    "post_closed_comments"
  }
}

impl Store for CommentDraftKey {
  fn store_name(&self) -> &'static str {
    "comment_drafts"
  }
}

pub trait Store {
  fn store_name(&self) -> &'static str;
}

impl Store for Login {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for () {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for ListCommunities {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for CreatePostReport {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for FollowCommunity {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for CommunityResponse {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for SavePost {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for BlockPerson {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for CreatePostLike {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for CreateCommentLike {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for SaveComment {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetReplies {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetPersonMentions {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetPrivateMessages {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for MarkCommentReplyAsRead {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for CreateComment {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for EditComment {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for Search {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetComment {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetModlog {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetPost {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetPosts {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetComments {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetCommunity {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for GetPersonDetails {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

impl Store for crate::client::GetSite {
  fn store_name(&self) -> &'static str {
    "query_gets"
  }
}

#[cfg(not(feature = "ssr"))]
use rexie::{ObjectStore, Rexie, TransactionMode};

#[derive(Debug, Error)]
pub enum IndexedDbError {
  #[cfg(not(feature = "ssr"))]
  #[error("rexie error: {0}")]
  Rexie(#[from] rexie::Error),
  #[cfg(not(feature = "ssr"))]
  #[error("serde wasm bindgen error: {0}")]
  SerdeWasmBindgen(#[from] serde_wasm_bindgen::Error),
  #[error("serde json error: {0}")]
  SerdeJson(#[from] serde_json::Error),
  #[error("lemmy error: {0}")]
  Lemmy(#[from] LemmyAppError),
}

#[derive(Clone)]
pub struct IndexedDb {
  #[cfg(not(feature = "ssr"))]
  pub rexie: Rexie,
}

#[cfg(not(feature = "ssr"))]
impl IndexedDb {
  async fn open() -> Result<Self, IndexedDbError> {
    let rexie = Rexie::builder("cache_v5")
      .version(1)
      .add_object_store(ObjectStore::new("post_closed_comments"))
      .add_object_store(ObjectStore::new("comment_drafts"))
      .add_object_store(ObjectStore::new("query_gets"))
      .add_object_store(ObjectStore::new("scroll_positions"))
      .build()
      .await?;
    Ok(Self { rexie })
  }
}

#[cfg(not(feature = "ssr"))]
impl IndexedDb {
  pub async fn save_scroll_position(path: String, query: String, position: i32) -> Result<(), IndexedDbError> {
    let key = ScrollPositionKey { path, query };
    let Ok(()) = Self::set(&key, &position).await else {
      return Ok(());
    };
    Ok(())
  }

  pub async fn get_scroll_position(path: String, query: String) -> Result<Option<i32>, IndexedDbError> {
    let key = ScrollPositionKey { path, query };
    let Ok(position) = Self::get(&key).await else {
      return Ok(None);
    };
    Ok(position)
  }
}

#[cfg(feature = "ssr")]
impl IndexedDb {
  pub async fn save_scroll_position(path: String, query: String, position: i32) -> Result<(), IndexedDbError> {
    Ok(())
  }

  pub async fn get_scroll_position(path: String, query: String) -> Result<Option<i32>, IndexedDbError> {
    Ok(None)
  }
}

#[cfg(not(feature = "ssr"))]
impl IndexedDb {
  pub async fn get_comment_draft(comment_id: i32, draft: Draft) -> Result<Option<String>, IndexedDbError> {
    Self::get(&CommentDraftKey { comment_id, draft }).await
  }

  pub async fn set_comment_draft(comment_id: i32, draft: Draft, content: String) -> Result<(), IndexedDbError> {
    Self::set(&CommentDraftKey { comment_id, draft }, &content).await
  }

  pub async fn del_comment_draft(comment_id: i32, draft: Draft) -> Result<(), IndexedDbError> {
    Self::del(&CommentDraftKey { comment_id, draft }).await
  }

  pub async fn get_post_closed_comments(post_id: i32) -> Result<Option<Vec<i32>>, IndexedDbError> {
    Self::get(&post_id).await
  }

  pub async fn set_post_closed_comments(post_id: i32, comment_ids: Vec<i32>) -> Result<(), IndexedDbError> {
    Self::set(&post_id, &comment_ids).await
  }
}

#[cfg(feature = "ssr")]
impl IndexedDb {
  pub async fn get_comment_draft(comment_id: i32, draft: Draft) -> Result<Option<String>, IndexedDbError> {
    Ok(None)
  }

  pub async fn set_comment_draft(comment_id: i32, draft: Draft, content: String) -> Result<(), IndexedDbError> {
    Ok(())
  }

  pub async fn del_comment_draft(comment_id: i32, draft: Draft) -> Result<(), IndexedDbError> {
    Ok(())
  }

  pub async fn get_post_closed_comments(post_id: i32) -> Result<Option<Vec<i32>>, IndexedDbError> {
    Ok(None)
  }

  pub async fn set_post_closed_comments(post_id: i32, comment_ids: Vec<i32>) -> Result<(), IndexedDbError> {
    Ok(())
  }
}

#[cfg(not(feature = "ssr"))]
impl IndexedDb {
  pub async fn get<Form, Response>(key: &Form) -> Result<Option<Response>, IndexedDbError>
  where
    Form: Serialize + Store,
    Response: DeserializeOwned,
  {
    let database = Self::open().await?;
    let transaction = database.rexie.transaction(&[key.store_name()], TransactionMode::ReadOnly)?;
    let object_store = transaction.store(key.store_name())?;
    let serialized_key = serde_json::to_string(key)?;
    if let Some(stored_value) = object_store.get(serde_wasm_bindgen::to_value(&serialized_key)?).await? {
      log!("    SUCCEEDED : {:#?}", serialized_key);
      Ok(Some(serde_wasm_bindgen::from_value::<Response>(stored_value)?))
    } else {
      log!("    FAILED : {:#?}", serialized_key);
      Ok(None)
    }
  }

  pub async fn set<Form, Response>(key: &Form, value: &Response) -> Result<(), IndexedDbError>
  where
    Form: Serialize + Store,
    Response: Serialize,
  {
    let database = Self::open().await?;
    let transaction = database.rexie.transaction(&[key.store_name()], TransactionMode::ReadWrite)?;
    let object_store = transaction.store(key.store_name())?;
    let serialized_key = serde_json::to_string(key)?;
    let indexed_db_key = serde_wasm_bindgen::to_value(&serialized_key)?;
    let stored_value = serde_wasm_bindgen::to_value(value)?;
    let _id = object_store.put(&stored_value, Some(&indexed_db_key)).await?;
    transaction.done().await?;
    log!("CACHED : {:#?}", serialized_key);
    Ok(())
  }

  pub async fn del<Form>(key: &Form) -> Result<(), IndexedDbError>
  where
    Form: Serialize + Store,
  {
    let database = Self::open().await?;
    let transaction = database.rexie.transaction(&[key.store_name()], TransactionMode::ReadWrite)?;
    let object_store = transaction.store(key.store_name())?;
    let serialized_key = serde_json::to_string(key)?;
    let indexed_db_key = serde_wasm_bindgen::to_value(&serialized_key)?;
    let _id = object_store.delete(indexed_db_key).await?;
    transaction.done().await?;
    Ok(())
  }
}

#[cfg(feature = "ssr")]
impl IndexedDb {
  pub async fn get<Form, Response>(key: &Form) -> Result<Option<Response>, IndexedDbError>
  where
    Form: Serialize + Store,
    Response: DeserializeOwned,
  {
    Ok(None)
  }

  pub async fn set<Form, Response>(key: &Form, value: &Response) -> Result<(), IndexedDbError>
  where
    Form: Serialize + Store,
    Response: Serialize,
  {
    Ok(())
  }

  pub async fn del<Form>(key: &Form) -> Result<(), IndexedDbError>
  where
    Form: Serialize + Store,
  {
    Ok(())
  }
}
