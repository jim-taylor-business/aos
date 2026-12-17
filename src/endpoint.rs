use crate::prelude::*;
use leptos_router::PossibleRouteMatch;
use std::{
  any::TypeId,
  sync::{Arc, LazyLock},
};

const ROOT_SEGMENT: &str = "";
const POST_SEGMENT: &str = "p";
const COMMUNITY_SEGMENT: &str = "c";
const USER_SEGMENT: &str = "u";
const SEARCH_SEGMENT: &str = "s";
const LOGIN_SEGMENT: &str = "l";

pub const POST_PARAM: &str = "post";
pub const COMMUNITY_PARAM: &str = "community";
pub const USER_PARAM: &str = "user";

pub const LIST_QUERY: Query<ListingType> = Query::new("list", || ListingType::All);
pub const SORT_QUERY: Query<SortType> = Query::new("sort", || SortType::Active);
pub const COMMENT_SORT_QUERY: Query<CommentSortType> = Query::new("sort", || CommentSortType::Top);
pub const PAGE_QUERY: Query<Vec<usize>> = Query::new("page", || vec![1]);
pub const CURSOR_QUERY: Query<Vec<(usize, String)>> = Query::new("page", Vec::new);
pub const BANS_QUERY: Query<Vec<BanType>> = Query::new("bans", Vec::new);
pub const TERM_QUERY: Query<String> = Query::new("term", String::new);
pub const KIND_QUERY: Query<SearchType> = Query::new("kind", || SearchType::Posts);
pub const PERSON_ID_QUERY: Query<i32> = Query::new("person_id", || 0);
pub const ERROR_QUERY: Query<String> = Query::new("error", String::new);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
  Home,
  Community,
  User,
  Post,
  Search,
  CommunitySearch,
  UserSearch,
  PostSearch,
  Login,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Endpoint {
  pub page: Page,
  params: BTreeMap<String, String>,
  query: BTreeMap<String, String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Cached {
  None,
  Posts,
  Search,
}

#[derive(Clone, Copy, PartialEq)]
enum Scroll {
  Top,
  Keep,
}

#[derive(Clone, Copy)]
pub struct Nav {
  scroll: Scroll,
  evict: bool,
}

impl Nav {
  pub const LINK: Nav = Nav { scroll: Scroll::Top, evict: false };
  pub const FRESH: Nav = Nav { scroll: Scroll::Top, evict: true };
  pub const MORE: Nav = Nav { scroll: Scroll::Keep, evict: false };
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

pub trait QueryValue: Sized + 'static {
  fn encode(&self) -> String;
  fn decode(raw: &str) -> Option<Self>;
}

pub trait Plain: Serialize + DeserializeOwned + 'static {}

impl Plain for ListingType {}
impl Plain for SortType {}
impl Plain for SearchType {}
impl Plain for CommentSortType {}
impl Plain for BanType {}
impl Plain for usize {}

impl<T: Plain> QueryValue for T {
  fn encode(&self) -> String {
    serde_json::to_string(self).expect("internal query values are serializable")
  }

  fn decode(raw: &str) -> Option<Self> {
    decode_query_value(Some(raw.to_owned()))
  }
}

impl<T: Plain> QueryValue for Vec<T> {
  fn encode(&self) -> String {
    encode_query_vec(self)
  }

  fn decode(raw: &str) -> Option<Self> {
    decode_query_vec(Some(raw.to_owned()))
  }
}

impl QueryValue for Vec<(usize, String)> {
  fn encode(&self) -> String {
    encode_query_tuples(self)
  }

  fn decode(raw: &str) -> Option<Self> {
    decode_query_tuples(Some(raw.to_owned()))
  }
}

impl QueryValue for String {
  fn encode(&self) -> String {
    self.clone()
  }

  fn decode(raw: &str) -> Option<Self> {
    Some(raw.to_owned())
  }
}

impl QueryValue for i32 {
  fn encode(&self) -> String {
    self.to_string()
  }

  fn decode(raw: &str) -> Option<Self> {
    raw.parse().ok()
  }
}

pub struct Query<T: 'static> {
  pub key: &'static str,
  pub default: fn() -> T,
}

impl<T: 'static> Query<T> {
  pub const fn new(key: &'static str, default: fn() -> T) -> Self {
    Self { key, default }
  }
}

impl<T: 'static> Clone for Query<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T: 'static> Copy for Query<T> {}

#[derive(Clone)]
struct Slot {
  key: &'static str,
  kind: fn() -> TypeId,
  normalize: fn(&str) -> Option<String>,
}

impl Slot {
  fn of<T: QueryValue>(query: Query<T>) -> Self {
    Self { key: query.key, kind: TypeId::of::<T>, normalize: |raw| T::decode(raw).map(|value| value.encode()) }
  }
}

struct PageDecl {
  page: Page,
  pattern: Arc<dyn PossibleRouteMatch + Send + Sync>,
  segments: Vec<PathSegment>,
  queries: Vec<Slot>,
  search: Page,
  carry: &'static [&'static str],
  disabled: &'static [SearchType],
  cache: Cached,
}

impl PageDecl {
  fn new(page: Page, pattern: impl PossibleRouteMatch + Send + Sync + 'static, queries: &[Slot]) -> Self {
    let mut segments = Vec::new();
    pattern.generate_path(&mut segments);
    Self {
      page,
      pattern: Arc::new(pattern),
      segments,
      queries: queries.to_vec(),
      search: Page::Search,
      carry: &[],
      disabled: &[],
      cache: Cached::None,
    }
  }

  fn search(mut self, page: Page, carry: &'static [&'static str]) -> Self {
    self.search = page;
    self.carry = carry;
    self
  }

  fn disabled(mut self, kinds: &'static [SearchType]) -> Self {
    self.disabled = kinds;
    self
  }

  fn cached(mut self, cache: Cached) -> Self {
    self.cache = cache;
    self
  }
}

const SCOPED: &[SearchType] = &[SearchType::Communities, SearchType::Users];
const BARE: &[SearchType] = &[SearchType::Communities, SearchType::Users, SearchType::Posts, SearchType::Comments];

fn searching<A, B>(scope: (A, B)) -> (A, B, StaticSegment<&'static str>) {
  (scope.0, scope.1, StaticSegment(SEARCH_SEGMENT))
}

static SITE: LazyLock<Vec<PageDecl>> = LazyLock::new(|| {
  let error = Slot::of(ERROR_QUERY);
  let listing = [Slot::of(LIST_QUERY), Slot::of(SORT_QUERY), Slot::of(CURSOR_QUERY), Slot::of(BANS_QUERY), error.clone()];
  let search = [
    Slot::of(TERM_QUERY),
    Slot::of(KIND_QUERY),
    Slot::of(SORT_QUERY),
    Slot::of(LIST_QUERY),
    Slot::of(PAGE_QUERY),
    Slot::of(PERSON_ID_QUERY),
    error.clone(),
  ];
  let user = [Slot::of(PAGE_QUERY), Slot::of(PERSON_ID_QUERY), error.clone()];
  let post = [Slot::of(COMMENT_SORT_QUERY), error.clone()];
  let community = || (StaticSegment(COMMUNITY_SEGMENT), ParamSegment(COMMUNITY_PARAM));
  let person = || (StaticSegment(USER_SEGMENT), ParamSegment(USER_PARAM));
  let thread = || (StaticSegment(POST_SEGMENT), ParamSegment(POST_PARAM));
  vec![
    PageDecl::new(Page::Home, StaticSegment(ROOT_SEGMENT), &listing).cached(Cached::Posts),
    PageDecl::new(Page::Community, community(), &listing)
      .search(Page::CommunitySearch, &[SORT_QUERY.key, LIST_QUERY.key, ERROR_QUERY.key])
      .disabled(SCOPED)
      .cached(Cached::Posts),
    PageDecl::new(Page::User, person(), &user).search(Page::UserSearch, &[ERROR_QUERY.key]).disabled(SCOPED),
    PageDecl::new(Page::Post, thread(), &post).search(Page::PostSearch, &[ERROR_QUERY.key]).disabled(BARE),
    PageDecl::new(Page::Search, StaticSegment(SEARCH_SEGMENT), &search).search(Page::Search, &[]).cached(Cached::Search),
    PageDecl::new(Page::CommunitySearch, searching(community()), &search).search(Page::CommunitySearch, &[]).disabled(SCOPED).cached(Cached::Search),
    PageDecl::new(Page::UserSearch, searching(person()), &search).search(Page::UserSearch, &[]).disabled(SCOPED).cached(Cached::Search),
    PageDecl::new(Page::PostSearch, searching(thread()), &search).search(Page::PostSearch, &[]).disabled(BARE).cached(Cached::Search),
    PageDecl::new(Page::Login, StaticSegment(LOGIN_SEGMENT), &[error]).disabled(BARE),
  ]
});

impl Page {
  fn decl(self) -> &'static PageDecl {
    SITE.iter().find(|decl| decl.page == self).expect("every page is declared in the site map")
  }

  pub fn pattern(self) -> Arc<dyn PossibleRouteMatch + Send + Sync> {
    self.decl().pattern.clone()
  }

  pub fn routed<V: IntoView + 'static>(self, view: fn() -> V) -> impl Fn() -> V + Clone + Send + 'static {
    move || {
      provide_endpoint(self);
      view()
    }
  }
}

impl Endpoint {
  pub fn new(page: Page) -> Self {
    Self { page, params: BTreeMap::new(), query: BTreeMap::new() }
  }

  fn decl(&self) -> &'static PageDecl {
    self.page.decl()
  }

  fn read<P, Q>(page: Page, params: P, query: Q) -> Self
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    let mut endpoint = Self::new(page);
    for segment in &page.decl().segments {
      if let PathSegment::Param(name) = segment {
        endpoint.params.insert(name.to_string(), params(name));
      }
    }
    for slot in &page.decl().queries {
      if let Some(value) = query(slot.key).and_then(|raw| (slot.normalize)(&raw)) {
        endpoint.query.insert(slot.key.to_owned(), value);
      }
    }
    endpoint
  }

  pub fn param(&self, key: &str) -> Option<&str> {
    self.params.get(key).map(String::as_str)
  }

  pub fn with_param(mut self, key: &str, value: impl ToString) -> Self {
    self.params.insert(key.to_owned(), value.to_string());
    self
  }

  fn declares<T: 'static>(&self, query: Query<T>) -> bool {
    self.decl().queries.iter().any(|slot| slot.key == query.key && (slot.kind)() == TypeId::of::<T>())
  }

  pub fn find<T: QueryValue>(&self, query: Query<T>) -> Option<T> {
    if self.declares(query) { self.query.get(query.key).and_then(|raw| T::decode(raw)) } else { None }
  }

  pub fn get<T: QueryValue>(&self, query: Query<T>) -> T {
    self.find(query).unwrap_or_else(query.default)
  }

  pub fn with<T: QueryValue>(mut self, query: Query<T>, value: Option<T>) -> Self {
    if self.declares(query) {
      match value {
        Some(value) => self.query.insert(query.key.to_owned(), value.encode()),
        None => self.query.remove(query.key),
      };
    }
    self
  }

  pub fn without<T: 'static>(mut self, query: Query<T>) -> Self {
    if self.decl().queries.iter().any(|slot| slot.key == query.key) {
      self.query.remove(query.key);
    }
    self
  }

  pub fn is_search(&self) -> bool {
    self.decl().search == self.page
  }

  pub fn searches(&self, kind: SearchType) -> bool {
    !self.decl().disabled.contains(&kind)
  }

  pub fn search_endpoint(&self) -> Self {
    let decl = self.decl();
    if self.is_search() {
      return self.clone();
    }
    let mut endpoint = Self::new(decl.search);
    endpoint.params = self.params.clone();
    for key in decl.carry {
      if let Some(value) = self.query.get(*key) {
        endpoint.query.insert((*key).to_owned(), value.clone());
      }
    }
    endpoint
  }

  pub fn path(&self) -> String {
    let mut path = String::new();
    for segment in &self.decl().segments {
      match segment {
        PathSegment::Static(name) if !name.is_empty() => {
          path.push('/');
          path.push_str(name);
        }
        PathSegment::Param(name) => {
          path.push('/');
          path.push_str(self.param(name).unwrap_or_default());
        }
        _ => {}
      }
    }
    if path.is_empty() { "/".to_owned() } else { path }
  }

  pub fn query_params(&self) -> Vec<(String, String)> {
    self.decl().queries.iter().filter_map(|slot| self.query.get(slot.key).map(|value| (slot.key.to_owned(), value.clone()))).collect()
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

#[derive(Clone)]
struct EndpointContext(Memo<Endpoint>);

fn provide_endpoint(page: Page) -> Memo<Endpoint> {
  let params = use_params_map();
  let search = use_location().search;
  let endpoint = Memo::new(move |_| {
    let params = params.get();
    let query: Vec<(String, String)> = serde_urlencoded::from_str(&search.get()).unwrap_or_default();
    Endpoint::read(page, |key| params.get(key).unwrap_or_default(), |key| query.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone()))
  });
  provide_context(EndpointContext(endpoint));
  endpoint
}

pub fn use_endpoint() -> Memo<Endpoint> {
  expect_context::<EndpointContext>().0
}

pub trait EndpointMemo {
  fn select<T: Send + Sync + PartialEq + 'static>(&self, read: impl Fn(&Endpoint) -> T + Send + Sync + 'static) -> Memo<T>;
  fn query<T: QueryValue + Send + Sync + PartialEq>(&self, query: Query<T>) -> Memo<T>;
  fn found<T: QueryValue + Send + Sync + PartialEq>(&self, query: Query<T>) -> Memo<Option<T>>;
  fn param(&self, key: &'static str) -> Memo<Option<String>>;
}

impl EndpointMemo for Memo<Endpoint> {
  fn select<T: Send + Sync + PartialEq + 'static>(&self, read: impl Fn(&Endpoint) -> T + Send + Sync + 'static) -> Memo<T> {
    let endpoint = *self;
    Memo::new(move |_| endpoint.with(|endpoint| read(endpoint)))
  }

  fn query<T: QueryValue + Send + Sync + PartialEq>(&self, query: Query<T>) -> Memo<T> {
    self.select(move |endpoint| endpoint.get(query))
  }

  fn found<T: QueryValue + Send + Sync + PartialEq>(&self, query: Query<T>) -> Memo<Option<T>> {
    self.select(move |endpoint| endpoint.find(query))
  }

  fn param(&self, key: &'static str) -> Memo<Option<String>> {
    self.select(move |endpoint| endpoint.param(key).map(str::to_owned))
  }
}

#[derive(Clone, Copy)]
pub struct Navigator {
  auth: Signal<Option<String>>,
  instance: Signal<Option<String>>,
  row: Option<Signal<Option<NodeRef<Div>>>>,
}

pub fn use_navigator() -> Navigator {
  let ReadAuthCookie(auth) = expect_context::<ReadAuthCookie>();
  let ReadInstanceCookie(instance) = expect_context::<ReadInstanceCookie>();
  Navigator { auth, instance, row: None }
}

impl Navigator {
  pub fn scrolling(mut self, row: Signal<Option<NodeRef<Div>>>) -> Self {
    self.row = Some(row);
    self
  }

  pub fn go(&self, to: Endpoint, nav: Nav) -> String {
    let url = to.url();

    #[cfg(not(feature = "ssr"))]
    {
      // if expect_context::<RwSignal<OnlineSetter>>().get_untracked().0 {
      #[cfg(feature = "hydrate")]
      if nav.evict {
        self.evict(&to);
      }
      // }

      let reset = nav.scroll == Scroll::Top;
      let destination_path = to.path();
      let destination_query = to.query_string();
      // log!("         ABOUT TO USE LOCATION: {destination_path}");
      if reset && use_location().pathname.get_untracked() == destination_path {
        if let Some(element) = self.row.and_then(|row| row.get_untracked()).and_then(|node_ref| node_ref.get()) {
          element.set_scroll_left(0);
        }
      }

      let options =
        if reset { NavigateOptions::default() } else { NavigateOptions { resolve: true, replace: true, scroll: false, state: State::default() } };
      let navigate = use_navigate();
      let destination_url = url.clone();
      spawn_local_scoped(async move {
        if reset && let Err(err) = IndexedDb::save_scroll_position(destination_path, destination_query, 0).await {
          // error!("failed to reset destination scroll position: {err}");
        }
        navigate(&destination_url, options);
      });
    }

    url
  }

  #[cfg(feature = "hydrate")]
  fn evict(&self, to: &Endpoint) {
    let auth = self.auth.get_untracked();
    let instance = self.instance.get_untracked();
    match to.decl().cache {
      Cached::Posts => {
        let bans = to.get(BANS_QUERY);
        let form = GetPosts {
          type_: Some(to.get(LIST_QUERY)),
          sort: Some(to.get(SORT_QUERY)),
          community_name: to.param(COMMUNITY_PARAM).map(str::to_owned),
          community_id: None,
          page: None,
          limit: Some(50),
          saved_only: None,
          disliked_only: None,
          liked_only: None,
          page_cursor: None,
          show_hidden: Some(true),
          show_nsfw: Some(bans.contains(&BanType::Nsfw)),
          show_read: Some(true),
        };
        let key = GetCacheKey::<GetPosts> { form, auth, instance, ban: bans.contains(&BanType::Ban) };
        expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<GetPosts>), (i64, LemmyAppResult<GetPostsResponse>)>>>().update(|cache| {
          cache.remove(&(0, key));
        });
      }
      Cached::Search => {
        let person_id = to.find(PERSON_ID_QUERY);
        let form = Search {
          q: to.get(TERM_QUERY),
          type_: Some(to.get(KIND_QUERY)),
          sort: Some(to.get(SORT_QUERY)),
          community_name: if person_id.is_some() { None } else { to.param(COMMUNITY_PARAM).map(str::to_owned) },
          community_id: None,
          page: Some(1i64),
          limit: Some(50),
          creator_id: person_id.map(PersonId),
          listing_type: to.find(LIST_QUERY),
          post_title_only: None,
        };
        let key = GetCacheKey::<Search> { form, auth, instance, ban: false };
        expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<Search>), (i64, LemmyAppResult<SearchResponse>)>>>().update(|cache| {
          cache.remove(&(1, key));
        });
      }
      Cached::None => {}
    }
  }
}
