use crate::prelude::*;
use std::marker::PhantomData;

const ROOT_SEGMENT: &str = "";
const POST_SEGMENT: &str = "p";
const COMMUNITY_SEGMENT: &str = "c";
const USER_SEGMENT: &str = "u";
const SEARCH_SEGMENT: &str = "s";
const LOGIN_SEGMENT: &str = "l";

const ID_PARAM: &str = "id";
const NAME_PARAM: &str = "name";

const LIST_QUERY: &str = "list";
const SORT_QUERY: &str = "sort";
const PAGE_QUERY: &str = "page";
const BANS_QUERY: &str = "bans";
const TERM_QUERY: &str = "term";
const KIND_QUERY: &str = "kind";
const PERSON_ID_QUERY: &str = "person_id";
const ERROR_QUERY: &str = "error";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ListingQuery {
  pub list: Option<ListingType>,
  pub sort: Option<SortType>,
  pub page: Option<Vec<(usize, String)>>,
  pub bans: Option<Vec<BanType>>,
  pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchQuery {
  pub term: Option<String>,
  pub kind: Option<SearchType>,
  pub sort: Option<SortType>,
  pub list: Option<ListingType>,
  pub page: Option<Vec<usize>>,
  pub person_id: Option<i32>,
  pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserQuery {
  pub page: Option<Vec<usize>>,
  pub person_id: Option<i32>,
  pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PostQuery {
  pub sort: Option<CommentSortType>,
  pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LoginQuery {
  pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum InternalEndpointData {
  Home { query: ListingQuery },
  Post { id: String, query: PostQuery },
  Community { name: String, query: ListingQuery },
  User { name: String, query: UserQuery },
  Search { query: SearchQuery },
  PostSearch { id: String, query: SearchQuery },
  CommunitySearch { name: String, query: SearchQuery },
  UserSearch { name: String, query: SearchQuery },
  Login { query: LoginQuery },
  Other { path: String },
}

fn decode_query_value<T: DeserializeOwned>(value: Option<String>) -> Option<T> {
  value.and_then(|value| serde_json::from_str(&value).ok())
}

fn encode_query_vec<T: Serialize>(values: &[T]) -> String {
  values
    .iter()
    .map(|value| serde_json::to_string(value).expect("internal query values are serializable").replace('%', "%25").replace('_', "%5F"))
    .collect::<Vec<_>>()
    .join("_")
}

fn decode_query_vec<T: DeserializeOwned>(value: Option<String>) -> Option<Vec<T>> {
  let value = value?;
  if value.is_empty() {
    return Some(Vec::new());
  }
  value
    .split('_')
    .map(|item| {
      let mut decoded = String::with_capacity(item.len());
      let mut chars = item.chars();
      while let Some(character) = chars.next() {
        if character == '%' {
          match (chars.next(), chars.next()) {
            (Some('2'), Some('5')) => decoded.push('%'),
            (Some('5'), Some('F')) => decoded.push('_'),
            _ => return None,
          }
        } else {
          decoded.push(character);
        }
      }
      serde_json::from_str(&decoded).ok()
    })
    .collect()
}

fn encode_query_tuples<T: Serialize, U: Serialize>(values: &[(T, U)]) -> String {
  fn encode<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("internal query values are serializable").replace('%', "%25").replace('_', "%5F").replace('-', "%2D")
  }
  values.iter().map(|(first, second)| format!("{}-{}", encode(first), encode(second))).collect::<Vec<_>>().join("_")
}

fn decode_query_tuples<T: DeserializeOwned, U: DeserializeOwned>(value: Option<String>) -> Option<Vec<(T, U)>> {
  let value = value?;
  if value.is_empty() {
    return Some(Vec::new());
  }
  value
    .split('_')
    .map(|tuple| {
      let mut parts = tuple.split('-');
      let first = parts.next()?;
      let second = parts.next()?;
      if parts.next().is_some() {
        return None;
      }
      let decode = |part: &str| {
        let mut decoded = String::with_capacity(part.len());
        let mut chars = part.chars();
        while let Some(character) = chars.next() {
          if character == '%' {
            match (chars.next(), chars.next()) {
              (Some('2'), Some('5')) => decoded.push('%'),
              (Some('5'), Some('F')) => decoded.push('_'),
              (Some('2'), Some('D')) => decoded.push('-'),
              _ => return None,
            }
          } else {
            decoded.push(character);
          }
        }
        Some(decoded)
      };
      let first = decode(first)?;
      let second = decode(second)?;
      Some((serde_json::from_str(&first).ok()?, serde_json::from_str(&second).ok()?))
    })
    .collect()
}

fn append_json_param<T: Serialize>(params: &mut Vec<(String, String)>, key: &str, value: &T) {
  params.push((key.to_owned(), serde_json::to_string(value).expect("internal query values are serializable")));
}

fn append_vec_param<T: Serialize>(params: &mut Vec<(String, String)>, key: &str, value: &[T]) {
  params.push((key.to_owned(), encode_query_vec(value)));
}

fn append_tuple_param<T: Serialize, U: Serialize>(params: &mut Vec<(String, String)>, key: &str, value: &[(T, U)]) {
  params.push((key.to_owned(), encode_query_tuples(value)));
}

impl InternalEndpointData {
  pub fn listing_query(&self) -> Option<&ListingQuery> {
    match self {
      Self::Home { query } | Self::Community { query, .. } => Some(query),
      _ => None,
    }
  }

  pub fn search_query(&self) -> Option<&SearchQuery> {
    match self {
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => Some(query),
      _ => None,
    }
  }

  pub fn post_query(&self) -> Option<&PostQuery> {
    match self {
      Self::Post { query, .. } => Some(query),
      _ => None,
    }
  }

  pub fn user_query(&self) -> Option<&UserQuery> {
    match self {
      Self::User { query, .. } => Some(query),
      _ => None,
    }
  }

  pub fn community_name(&self) -> Option<&str> {
    match self {
      Self::Community { name, .. } | Self::CommunitySearch { name, .. } => Some(name),
      _ => None,
    }
  }

  pub fn user_name(&self) -> Option<&str> {
    match self {
      Self::User { name, .. } | Self::UserSearch { name, .. } => Some(name),
      _ => None,
    }
  }

  pub fn post_id(&self) -> Option<&str> {
    match self {
      Self::Post { id, .. } | Self::PostSearch { id, .. } => Some(id),
      _ => None,
    }
  }

  pub fn list_type(&self) -> Option<ListingType> {
    self.listing_query().and_then(|query| query.list.clone()).or_else(|| self.search_query().and_then(|query| query.list))
  }

  pub fn sort_type(&self) -> Option<SortType> {
    self.listing_query().and_then(|query| query.sort.clone()).or_else(|| self.search_query().and_then(|query| query.sort))
  }

  pub fn search_term(&self) -> Option<String> {
    self.search_query().and_then(|query| query.term.clone())
  }

  pub fn search_kind(&self) -> Option<SearchType> {
    self.search_query().and_then(|query| query.kind)
  }

  pub fn bans(&self) -> Option<Vec<BanType>> {
    self.listing_query().and_then(|query| query.bans.clone())
  }

  pub fn person_id(&self) -> Option<i32> {
    self.search_query().and_then(|query| query.person_id).or_else(|| self.user_query().and_then(|query| query.person_id))
  }

  pub fn error_query(&self) -> Option<&str> {
    match self {
      Self::Home { query } | Self::Community { query, .. } => query.error.as_deref(),
      Self::Post { query, .. } => query.error.as_deref(),
      Self::User { query, .. } => query.error.as_deref(),
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.error.as_deref()
      }
      Self::Login { query } => query.error.as_deref(),
      Self::Other { .. } => None,
    }
  }

  pub fn path(&self) -> String {
    match self {
      Self::Home { .. } => "/".to_owned(),
      Self::Post { id, .. } => format!("/{POST_SEGMENT}/{id}"),
      Self::Community { name, .. } => format!("/{COMMUNITY_SEGMENT}/{name}"),
      Self::User { name, .. } => format!("/{USER_SEGMENT}/{name}"),
      Self::Search { .. } => format!("/{SEARCH_SEGMENT}"),
      Self::PostSearch { id, .. } => format!("/{POST_SEGMENT}/{id}/{SEARCH_SEGMENT}"),
      Self::CommunitySearch { name, .. } => format!("/{COMMUNITY_SEGMENT}/{name}/{SEARCH_SEGMENT}"),
      Self::UserSearch { name, .. } => format!("/{USER_SEGMENT}/{name}/{SEARCH_SEGMENT}"),
      Self::Login { .. } => format!("/{LOGIN_SEGMENT}"),
      Self::Other { path } => path.clone(),
    }
  }

  pub fn search_endpoint(&self) -> Self {
    match self {
      Self::Post { id, query } => Self::PostSearch { id: id.clone(), query: SearchQuery { error: query.error.clone(), ..SearchQuery::default() } },
      Self::PostSearch { id, query } => Self::PostSearch { id: id.clone(), query: query.clone() },
      Self::Community { name, query } => Self::CommunitySearch {
        name: name.clone(),
        query: SearchQuery { sort: query.sort, list: query.list, error: query.error.clone(), ..SearchQuery::default() },
      },
      Self::CommunitySearch { name, query } => Self::CommunitySearch { name: name.clone(), query: query.clone() },
      Self::User { name, query } => {
        Self::UserSearch { name: name.clone(), query: SearchQuery { error: query.error.clone(), ..SearchQuery::default() } }
      }
      Self::UserSearch { name, query } => Self::UserSearch { name: name.clone(), query: query.clone() },
      Self::Search { query } => Self::Search { query: query.clone() },
      _ => Self::Search { query: SearchQuery::default() },
    }
  }

  pub fn set_list(&mut self, list: Option<ListingType>) {
    match self {
      Self::Home { query } | Self::Community { query, .. } => query.list = list,
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.list = list
      }
      _ => {}
    }
  }

  pub fn set_sort(&mut self, sort: Option<SortType>) {
    match self {
      Self::Home { query } | Self::Community { query, .. } => query.sort = sort,
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.sort = sort
      }
      _ => {}
    }
  }

  pub fn set_bans(&mut self, bans: Option<Vec<BanType>>) {
    if let Self::Home { query } | Self::Community { query, .. } = self {
      query.bans = bans;
    }
  }

  pub fn set_search_kind(&mut self, kind: Option<SearchType>) {
    match self {
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.kind = kind
      }
      _ => {}
    }
  }

  pub fn set_search_term(&mut self, term: Option<String>) {
    match self {
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.term = term
      }
      _ => {}
    }
  }

  pub fn with_page(mut self, page: Vec<usize>) -> Self {
    match &mut self {
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.page = Some(page)
      }
      Self::User { query, .. } => query.page = Some(page),
      _ => {}
    }
    self
  }

  pub fn with_listing_page(mut self, page: Vec<(usize, String)>) -> Self {
    if let Self::Home { query } | Self::Community { query, .. } = &mut self {
      query.page = Some(page);
    }
    self
  }

  pub fn clear_page(&mut self) {
    match self {
      Self::Home { query } | Self::Community { query, .. } => query.page = None,
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        query.page = None
      }
      Self::User { query, .. } => query.page = None,
      _ => {}
    }
  }

  pub fn query_params(&self) -> Vec<(String, String)> {
    let mut params = Vec::new();
    match self {
      Self::Home { query } | Self::Community { query, .. } => {
        if let Some(value) = &query.list {
          append_json_param(&mut params, LIST_QUERY, value);
        }
        if let Some(value) = &query.sort {
          append_json_param(&mut params, SORT_QUERY, value);
        }
        if let Some(value) = &query.page {
          append_tuple_param(&mut params, PAGE_QUERY, value);
        }
        if let Some(value) = &query.bans {
          append_vec_param(&mut params, BANS_QUERY, value);
        }
        if let Some(value) = &query.error {
          params.push((ERROR_QUERY.into(), value.clone()));
        }
      }
      Self::Search { query } | Self::PostSearch { query, .. } | Self::CommunitySearch { query, .. } | Self::UserSearch { query, .. } => {
        if let Some(value) = &query.term {
          params.push((TERM_QUERY.into(), value.clone()));
        }
        if let Some(value) = &query.kind {
          append_json_param(&mut params, KIND_QUERY, value);
        }
        if let Some(value) = &query.sort {
          append_json_param(&mut params, SORT_QUERY, value);
        }
        if let Some(value) = &query.list {
          append_json_param(&mut params, LIST_QUERY, value);
        }
        if let Some(value) = &query.page {
          append_vec_param(&mut params, PAGE_QUERY, value);
        }
        if let Some(value) = query.person_id {
          params.push((PERSON_ID_QUERY.into(), value.to_string()));
        }
        if let Some(value) = &query.error {
          params.push((ERROR_QUERY.into(), value.clone()));
        }
      }
      Self::User { query, .. } => {
        if let Some(value) = &query.page {
          append_vec_param(&mut params, PAGE_QUERY, value);
        }
        if let Some(value) = query.person_id {
          params.push((PERSON_ID_QUERY.into(), value.to_string()));
        }
        if let Some(value) = &query.error {
          params.push((ERROR_QUERY.into(), value.clone()));
        }
      }
      Self::Post { query, .. } => {
        if let Some(value) = &query.sort {
          append_json_param(&mut params, SORT_QUERY, value);
        }
        if let Some(value) = &query.error {
          params.push((ERROR_QUERY.into(), value.clone()));
        }
      }
      Self::Login { query } => {
        if let Some(value) = &query.error {
          params.push((ERROR_QUERY.into(), value.clone()));
        }
      }
      Self::Other { .. } => {}
    }
    params
  }

  pub fn url(&self) -> String {
    let path = self.path();
    let params = self.query_params();
    if params.is_empty() {
      path
    } else {
      format!("{path}?{}", serde_urlencoded::to_string(params).expect("internal query parameters are serializable"))
    }
  }

  pub fn query_string(&self) -> String {
    serde_urlencoded::to_string(self.query_params()).expect("internal query parameters are serializable")
  }
}

fn endpoint_listing_query<Q: Fn(&str) -> Option<String>>(query: &Q) -> ListingQuery {
  let error = query(ERROR_QUERY);
  ListingQuery {
    list: decode_query_value(query(LIST_QUERY)),
    sort: decode_query_value(query(SORT_QUERY)),
    page: decode_query_tuples(query(PAGE_QUERY)),
    bans: decode_query_vec(query(BANS_QUERY)),
    error,
  }
}

fn endpoint_search_query<Q: Fn(&str) -> Option<String>>(query: &Q) -> SearchQuery {
  SearchQuery {
    term: query(TERM_QUERY),
    kind: decode_query_value(query(KIND_QUERY)),
    sort: decode_query_value(query(SORT_QUERY)),
    list: decode_query_value(query(LIST_QUERY)),
    page: decode_query_vec(query(PAGE_QUERY)),
    person_id: query(PERSON_ID_QUERY).and_then(|value| value.parse().ok()),
    error: query(ERROR_QUERY),
  }
}

pub trait InternalEndpointComponent {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static;

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>;
}

impl InternalEndpointComponent for DefaultProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    StaticSegment(ROOT_SEGMENT)
  }

  fn endpoint<P, Q>(_: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::Home { query: endpoint_listing_query(&query) }
  }
}

impl InternalEndpointComponent for PostProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(POST_SEGMENT), ParamSegment(ID_PARAM))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::Post { id: params(ID_PARAM), query: PostQuery { sort: decode_query_value(query(SORT_QUERY)), error: query(ERROR_QUERY) } }
  }
}

impl InternalEndpointComponent for CommunityProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(COMMUNITY_SEGMENT), ParamSegment(NAME_PARAM))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::Community { name: params(NAME_PARAM), query: endpoint_listing_query(&query) }
  }
}

impl InternalEndpointComponent for UserProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(USER_SEGMENT), ParamSegment(NAME_PARAM))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::User {
      name: params(NAME_PARAM),
      query: UserQuery {
        page: decode_query_vec(query(PAGE_QUERY)),
        person_id: query(PERSON_ID_QUERY).and_then(|value| value.parse().ok()),
        error: query(ERROR_QUERY),
      },
    }
  }
}

impl InternalEndpointComponent for DefaultSearchProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    StaticSegment(SEARCH_SEGMENT)
  }

  fn endpoint<P, Q>(_: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::Search { query: endpoint_search_query(&query) }
  }
}

impl InternalEndpointComponent for PostSearchProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(POST_SEGMENT), ParamSegment(ID_PARAM), StaticSegment(SEARCH_SEGMENT))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::PostSearch { id: params(ID_PARAM), query: endpoint_search_query(&query) }
  }
}

impl InternalEndpointComponent for CommunitySearchProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(COMMUNITY_SEGMENT), ParamSegment(NAME_PARAM), StaticSegment(SEARCH_SEGMENT))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::CommunitySearch { name: params(NAME_PARAM), query: endpoint_search_query(&query) }
  }
}

impl InternalEndpointComponent for UserSearchProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(USER_SEGMENT), ParamSegment(NAME_PARAM), StaticSegment(SEARCH_SEGMENT))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::UserSearch { name: params(NAME_PARAM), query: endpoint_search_query(&query) }
  }
}

impl InternalEndpointComponent for LoginProps {
  fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    StaticSegment(LOGIN_SEGMENT)
  }

  fn endpoint<P, Q>(_: P, query: Q) -> InternalEndpointData
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    InternalEndpointData::Login { query: LoginQuery { error: query(ERROR_QUERY) } }
  }
}

#[derive(Clone)]
pub struct InternalEndpointSignals {
  pub endpoint: Memo<InternalEndpointData>,
  pub community_name: Memo<Option<String>>,
  pub user_name: Memo<String>,
  pub post_id: Memo<Option<String>>,
  pub list_type: Memo<ListingType>,
  pub sort_type: Memo<Option<SortType>>,
  pub listing_list: Memo<ListingType>,
  pub listing_sort: Memo<SortType>,
  pub listing_page: Memo<Vec<(usize, String)>>,
  pub listing_bans: Memo<Vec<BanType>>,
  pub search_kind: Memo<SearchType>,
  pub search_list: Memo<Option<ListingType>>,
  pub search_sort: Memo<SortType>,
  pub search_page: Memo<Vec<usize>>,
  pub search_term: Memo<String>,
  pub person_id: Memo<Option<i32>>,
  pub error_query: Memo<Option<String>>,
  pub post_sort: Memo<CommentSortType>,
  pub user_page: Memo<Vec<usize>>,
}

#[derive(Clone)]
struct InternalEndpointContext(InternalEndpointSignals);

fn endpoint_memo<T: Send + Sync + PartialEq + 'static>(
  endpoint: Memo<InternalEndpointData>,
  read: impl Fn(&InternalEndpointData) -> T + Send + Sync + 'static,
) -> Memo<T> {
  Memo::new(move |_| {
    let endpoint = endpoint.get();
    read(&endpoint)
  })
}

pub struct InternalEndpoint<C> {
  pub signals: InternalEndpointSignals,
  marker: PhantomData<fn() -> C>,
}

impl<C: InternalEndpointComponent> InternalEndpoint<C> {
  pub fn route() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    C::route()
  }

  pub fn new() -> Self {
    let params = use_params_map();
    let query = use_query_map();
    let endpoint = Memo::new(move |_| {
      let params = params.get();
      let query = query.get();
      C::endpoint(|key| params.get(key).unwrap_or_default(), |key| query.get(key))
    });
    let signals = InternalEndpointSignals {
      community_name: endpoint_memo(endpoint.clone(), |endpoint| endpoint.community_name().map(str::to_owned)),
      user_name: endpoint_memo(endpoint.clone(), |endpoint| endpoint.user_name().unwrap_or_default().to_owned()),
      post_id: endpoint_memo(endpoint.clone(), |endpoint| endpoint.post_id().map(str::to_owned)),
      list_type: endpoint_memo(endpoint.clone(), |endpoint| endpoint.list_type().unwrap_or(ListingType::All)),
      sort_type: endpoint_memo(endpoint.clone(), |endpoint| endpoint.sort_type()),
      listing_list: endpoint_memo(endpoint.clone(), |endpoint| {
        endpoint.listing_query().and_then(|query| query.list.clone()).unwrap_or(ListingType::All)
      }),
      listing_sort: endpoint_memo(endpoint.clone(), |endpoint| {
        endpoint.listing_query().and_then(|query| query.sort.clone()).unwrap_or(SortType::Active)
      }),
      listing_page: endpoint_memo(endpoint.clone(), |endpoint| endpoint.listing_query().and_then(|query| query.page.clone()).unwrap_or_default()),
      listing_bans: endpoint_memo(endpoint.clone(), |endpoint| endpoint.listing_query().and_then(|query| query.bans.clone()).unwrap_or_default()),
      search_kind: endpoint_memo(endpoint.clone(), |endpoint| endpoint.search_query().and_then(|query| query.kind).unwrap_or(SearchType::Posts)),
      search_list: endpoint_memo(endpoint.clone(), |endpoint| endpoint.search_query().and_then(|query| query.list)),
      search_sort: endpoint_memo(endpoint.clone(), |endpoint| endpoint.search_query().and_then(|query| query.sort).unwrap_or(SortType::Active)),
      search_page: endpoint_memo(endpoint.clone(), |endpoint| endpoint.search_query().and_then(|query| query.page.clone()).unwrap_or(vec![1usize])),
      search_term: endpoint_memo(endpoint.clone(), |endpoint| endpoint.search_query().and_then(|query| query.term.clone()).unwrap_or_default()),
      person_id: endpoint_memo(endpoint.clone(), |endpoint| endpoint.person_id()),
      error_query: endpoint_memo(endpoint.clone(), |endpoint| endpoint.error_query().map(str::to_owned)),
      post_sort: endpoint_memo(endpoint.clone(), |endpoint| endpoint.post_query().and_then(|query| query.sort).unwrap_or(CommentSortType::Top)),
      user_page: endpoint_memo(endpoint.clone(), |endpoint| endpoint.user_query().and_then(|query| query.page.clone()).unwrap_or(vec![1usize])),
      endpoint,
    };
    provide_context(InternalEndpointContext(signals.clone()));
    Self { signals, marker: PhantomData }
  }

  pub fn get(&self) -> InternalEndpointData {
    self.signals.endpoint.get()
  }
}

pub fn use_internal_endpoint_signals() -> InternalEndpointSignals {
  expect_context::<InternalEndpointContext>().0
}

#[derive(Clone, Debug)]
pub struct InternalNavigation {
  pub endpoint: InternalEndpointData,
  pub cache_entry: Option<InternalCacheEntry>,
}

#[derive(Clone, Debug)]
pub enum InternalCacheEntry {
  Posts(usize, GetCacheKey<GetPosts>),
  Post(GetCacheKey<GetPost>),
  Comments(GetCacheKey<GetComments>),
  Search(usize, GetCacheKey<Search>),
  User(usize, GetCacheKey<GetPersonDetails>),
}

pub fn internal_posts_cache_entry(
  endpoint: &InternalEndpointData,
  list: ListingType,
  sort: SortType,
  bans: &[BanType],
  auth: Option<String>,
  instance: Option<String>,
) -> Option<InternalCacheEntry> {
  let community_name = match endpoint {
    InternalEndpointData::Home { .. } => None,
    InternalEndpointData::Community { name, .. } => Some(name.clone()),
    _ => return None,
  };
  Some(InternalCacheEntry::Posts(
    0,
    GetCacheKey::<GetPosts> {
      form: GetPosts {
        type_: Some(list),
        sort: Some(sort),
        page: None,
        limit: Some(50),
        community_id: None,
        community_name,
        saved_only: None,
        liked_only: None,
        disliked_only: None,
        show_hidden: Some(true),
        show_read: Some(true),
        show_nsfw: Some(bans.contains(&BanType::Nsfw)),
        page_cursor: None,
      },
      auth,
      instance,
      ban: bans.contains(&BanType::Ban),
    },
  ))
}

pub fn internal_search_cache_entry(
  endpoint: &InternalEndpointData,
  term: String,
  kind: SearchType,
  sort: SortType,
  list: Option<ListingType>,
  person_id: Option<i32>,
  auth: Option<String>,
  instance: Option<String>,
) -> Option<InternalCacheEntry> {
  let community_name = match endpoint {
    InternalEndpointData::CommunitySearch { name, .. } => Some(name.clone()),
    InternalEndpointData::Search { .. } | InternalEndpointData::PostSearch { .. } | InternalEndpointData::UserSearch { .. } => None,
    _ => return None,
  };
  Some(InternalCacheEntry::Search(
    1,
    GetCacheKey {
      form: Search {
        q: term,
        type_: Some(kind),
        sort: Some(sort),
        community_name: if person_id.is_some() { None } else { community_name },
        community_id: None,
        page: Some(1),
        limit: Some(50),
        creator_id: person_id.map(PersonId),
        listing_type: list,
        post_title_only: None,
      },
      auth,
      instance,
      ban: false,
    },
  ))
}

impl InternalNavigation {
  pub fn new(endpoint: InternalEndpointData) -> Self {
    Self { endpoint, cache_entry: None }
  }

  pub fn with_cache_entry(mut self, cache_entry: InternalCacheEntry) -> Self {
    self.cache_entry = Some(cache_entry);
    self
  }

  pub fn url(&self) -> String {
    self.endpoint.url()
  }
}

pub fn internal_navigation_url(navigation: &InternalNavigation) -> String {
  navigation.url()
}

pub fn navigate_internal(navigation: InternalNavigation, scroll_element: Option<NodeRef<Div>>) -> String {
  navigate_internal_with_options(navigation, scroll_element, NavigateOptions::default(), true)
}

pub fn navigate_internal_pagination(navigation: InternalNavigation) -> String {
  navigate_internal_with_options(navigation, None, NavigateOptions { resolve: true, replace: true, scroll: false, state: State::default() }, false)
}

pub fn navigate_internal_with_options(
  navigation: InternalNavigation,
  scroll_element: Option<NodeRef<Div>>,
  options: NavigateOptions,
  reset_destination_scroll: bool,
) -> String {
  let url = navigation.url();

  #[cfg(not(feature = "ssr"))]
  {
    // if expect_context::<RwSignal<OnlineSetter>>().get_untracked().0 {
    #[cfg(feature = "hydrate")]
    if let Some(cache_entry) = navigation.cache_entry.as_ref() {
      match cache_entry {
        InternalCacheEntry::Posts(page, key) => {
          expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<GetPosts>), (i64, LemmyAppResult<GetPostsResponse>)>>>().update(|cache| {
            cache.remove(&(*page, key.clone()));
          });
        }
        InternalCacheEntry::Post(key) => {
          expect_context::<RwSignal<BTreeMap<GetCacheKey<GetPost>, (i64, LemmyAppResult<GetPostResponse>)>>>().update(|cache| {
            cache.remove(key);
          });
        }
        InternalCacheEntry::Comments(key) => {
          expect_context::<RwSignal<BTreeMap<GetCacheKey<GetComments>, (i64, LemmyAppResult<GetCommentsResponse>)>>>().update(|cache| {
            cache.remove(key);
          });
        }
        InternalCacheEntry::Search(page, key) => {
          expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<Search>), (i64, LemmyAppResult<SearchResponse>)>>>().update(|cache| {
            cache.remove(&(*page, key.clone()));
          });
        }
        InternalCacheEntry::User(page, key) => {
          expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<GetPersonDetails>), (i64, LemmyAppResult<GetPersonDetailsResponse>)>>>().update(
            |cache| {
              cache.remove(&(*page, key.clone()));
            },
          );
        }
      }
    }
    // }

    let destination_path = navigation.endpoint.path();
    let destination_query = navigation.endpoint.query_string();
    log!("         ABOUT TO USE LOCATION: {destination_path}");
    let current_path = use_location().pathname.get_untracked();
    if current_path == destination_path {
      if let Some(element) = scroll_element.and_then(|node_ref| node_ref.get()) {
        element.set_scroll_left(0);
      }
    }

    let navigate = use_navigate();
    let destination_url = url.clone();
    spawn_local_scoped(async move {
      if reset_destination_scroll && let Err(err) = IndexedDb::save_scroll_position(destination_path, destination_query, 0).await {
        // error!("failed to reset destination scroll position: {err}");
      }
      navigate(&destination_url, options);
    });
  }

  url
}
