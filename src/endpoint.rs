use crate::prelude::*;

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
  Site,
  Community(String),
  User(String),
  Post(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Page {
  Home(ListingQuery),
  Community(String, ListingQuery),
  User(String, UserQuery),
  Post(String, PostQuery),
  Search(Scope, SearchQuery),
  Login,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Endpoint {
  pub page: Page,
  pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ListingQuery {
  pub list: Option<ListingType>,
  pub sort: Option<SortType>,
  pub page: Option<Vec<(usize, String)>>,
  pub bans: Option<Vec<BanType>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchQuery {
  pub term: Option<String>,
  pub kind: Option<SearchType>,
  pub sort: Option<SortType>,
  pub list: Option<ListingType>,
  pub page: Option<Vec<usize>>,
  pub person_id: Option<i32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserQuery {
  pub page: Option<Vec<usize>>,
  pub person_id: Option<i32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PostQuery {
  pub sort: Option<CommentSortType>,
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

fn endpoint_listing_query<Q: Fn(&str) -> Option<String>>(query: &Q) -> ListingQuery {
  ListingQuery {
    list: decode_query_value(query(LIST_QUERY)),
    sort: decode_query_value(query(SORT_QUERY)),
    page: decode_query_tuples(query(PAGE_QUERY)),
    bans: decode_query_vec(query(BANS_QUERY)),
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
  }
}

fn endpoint_user_query<Q: Fn(&str) -> Option<String>>(query: &Q) -> UserQuery {
  UserQuery { page: decode_query_vec(query(PAGE_QUERY)), person_id: query(PERSON_ID_QUERY).and_then(|value| value.parse().ok()) }
}

fn endpoint_post_query<Q: Fn(&str) -> Option<String>>(query: &Q) -> PostQuery {
  PostQuery { sort: decode_query_value(query(SORT_QUERY)) }
}

impl Endpoint {
  fn new(page: Page) -> Self {
    Self { page, error: None }
  }

  pub fn home() -> Self {
    Self::new(Page::Home(ListingQuery::default()))
  }

  pub fn community(name: impl Into<String>) -> Self {
    Self::new(Page::Community(name.into(), ListingQuery::default()))
  }

  pub fn user(name: impl Into<String>) -> Self {
    Self::new(Page::User(name.into(), UserQuery::default()))
  }

  pub fn post(id: impl ToString) -> Self {
    Self::new(Page::Post(id.to_string(), PostQuery::default()))
  }

  pub fn search(scope: Scope) -> Self {
    Self::new(Page::Search(scope, SearchQuery::default()))
  }

  pub fn login() -> Self {
    Self::new(Page::Login)
  }

  pub fn with_error(mut self, error: impl Into<String>) -> Self {
    self.error = Some(error.into());
    self
  }
}

impl Endpoint {
  pub fn scope(&self) -> Scope {
    match &self.page {
      Page::Home(_) | Page::Login => Scope::Site,
      Page::Community(name, _) => Scope::Community(name.clone()),
      Page::User(name, _) => Scope::User(name.clone()),
      Page::Post(id, _) => Scope::Post(id.clone()),
      Page::Search(scope, _) => scope.clone(),
    }
  }

  pub fn community_name(&self) -> Option<&str> {
    match &self.page {
      Page::Community(name, _) | Page::Search(Scope::Community(name), _) => Some(name),
      _ => None,
    }
  }

  pub fn user_name(&self) -> Option<&str> {
    match &self.page {
      Page::User(name, _) | Page::Search(Scope::User(name), _) => Some(name),
      _ => None,
    }
  }

  pub fn post_id(&self) -> Option<&str> {
    match &self.page {
      Page::Post(id, _) | Page::Search(Scope::Post(id), _) => Some(id),
      _ => None,
    }
  }

  fn listing(&self) -> Option<&ListingQuery> {
    match &self.page {
      Page::Home(query) | Page::Community(_, query) => Some(query),
      _ => None,
    }
  }

  fn searching(&self) -> Option<&SearchQuery> {
    match &self.page {
      Page::Search(_, query) => Some(query),
      _ => None,
    }
  }

  pub fn is_search(&self) -> bool {
    self.searching().is_some()
  }

  pub fn sort_param(&self) -> Option<SortType> {
    self.listing().and_then(|query| query.sort).or_else(|| self.searching().and_then(|query| query.sort))
  }

  pub fn sort(&self) -> SortType {
    self.sort_param().unwrap_or(SortType::Active)
  }

  pub fn list_param(&self) -> Option<ListingType> {
    self.listing().and_then(|query| query.list).or_else(|| self.searching().and_then(|query| query.list))
  }

  pub fn list(&self) -> ListingType {
    self.list_param().unwrap_or(ListingType::All)
  }

  pub fn bans(&self) -> Vec<BanType> {
    self.listing().and_then(|query| query.bans.clone()).unwrap_or_default()
  }

  pub fn search_kind(&self) -> SearchType {
    self.searching().and_then(|query| query.kind).unwrap_or(SearchType::Posts)
  }

  pub fn search_term(&self) -> String {
    self.searching().and_then(|query| query.term.clone()).unwrap_or_default()
  }

  pub fn person_id(&self) -> Option<i32> {
    match &self.page {
      Page::Search(_, query) => query.person_id,
      Page::User(_, query) => query.person_id,
      _ => None,
    }
  }

  pub fn post_sort(&self) -> CommentSortType {
    match &self.page {
      Page::Post(_, query) => query.sort.unwrap_or(CommentSortType::Top),
      _ => CommentSortType::Top,
    }
  }

  pub fn cursor_pages(&self) -> Vec<(usize, String)> {
    self.listing().and_then(|query| query.page.clone()).unwrap_or_default()
  }

  pub fn numbered_pages(&self) -> Vec<usize> {
    let pages = match &self.page {
      Page::Search(_, query) => query.page.clone(),
      Page::User(_, query) => query.page.clone(),
      _ => None,
    };
    pages.unwrap_or(vec![1usize])
  }

  pub fn error(&self) -> Option<&str> {
    self.error.as_deref()
  }

  pub fn allows_search_kind(&self, kind: SearchType) -> bool {
    let site_wide = match &self.page {
      Page::Home(_) | Page::Search(Scope::Site, _) => true,
      _ => false,
    };
    match kind {
      SearchType::Users | SearchType::Communities => site_wide,
      SearchType::Posts | SearchType::Comments => site_wide || self.community_name().is_some() || self.user_name().is_some(),
      _ => true,
    }
  }
}

impl Endpoint {
  pub fn with_sort(mut self, sort: Option<SortType>) -> Self {
    match &mut self.page {
      Page::Home(query) | Page::Community(_, query) => query.sort = sort,
      Page::Search(_, query) => query.sort = sort,
      _ => {}
    }
    self
  }

  pub fn with_list(mut self, list: Option<ListingType>) -> Self {
    match &mut self.page {
      Page::Home(query) | Page::Community(_, query) => query.list = list,
      Page::Search(_, query) => query.list = list,
      _ => {}
    }
    self
  }

  pub fn with_bans(mut self, bans: Option<Vec<BanType>>) -> Self {
    if let Page::Home(query) | Page::Community(_, query) = &mut self.page {
      query.bans = bans;
    }
    self
  }

  pub fn with_search_kind(mut self, kind: Option<SearchType>) -> Self {
    if let Page::Search(_, query) = &mut self.page {
      query.kind = kind;
    }
    self
  }

  pub fn with_search_term(mut self, term: Option<String>) -> Self {
    if let Page::Search(_, query) = &mut self.page {
      query.term = term;
    }
    self
  }

  pub fn with_person(mut self, person_id: i32) -> Self {
    match &mut self.page {
      Page::Search(_, query) => query.person_id = Some(person_id),
      Page::User(_, query) => query.person_id = Some(person_id),
      _ => {}
    }
    self
  }

  pub fn with_post_sort(mut self, sort: Option<CommentSortType>) -> Self {
    if let Page::Post(_, query) = &mut self.page {
      query.sort = sort;
    }
    self
  }

  pub fn with_pages(mut self, pages: Vec<usize>) -> Self {
    match &mut self.page {
      Page::Search(_, query) => query.page = Some(pages),
      Page::User(_, query) => query.page = Some(pages),
      _ => {}
    }
    self
  }

  pub fn with_cursor_pages(mut self, pages: Vec<(usize, String)>) -> Self {
    if let Page::Home(query) | Page::Community(_, query) = &mut self.page {
      query.page = Some(pages);
    }
    self
  }

  pub fn first_page(mut self) -> Self {
    match &mut self.page {
      Page::Home(query) | Page::Community(_, query) => query.page = None,
      Page::Search(_, query) => query.page = None,
      Page::User(_, query) => query.page = None,
      _ => {}
    }
    self
  }

  pub fn search_endpoint(&self) -> Self {
    let (scope, query) = match &self.page {
      Page::Search(scope, query) => (scope.clone(), query.clone()),
      Page::Community(name, query) => (Scope::Community(name.clone()), SearchQuery { sort: query.sort, list: query.list, ..SearchQuery::default() }),
      Page::User(name, _) => (Scope::User(name.clone()), SearchQuery::default()),
      Page::Post(id, _) => (Scope::Post(id.clone()), SearchQuery::default()),
      Page::Home(_) | Page::Login => return Self::search(Scope::Site),
    };
    Self { page: Page::Search(scope, query), error: self.error.clone() }
  }
}

impl Scope {
  fn path_prefix(&self) -> String {
    match self {
      Scope::Site => String::new(),
      Scope::Community(name) => format!("/{COMMUNITY_SEGMENT}/{name}"),
      Scope::User(name) => format!("/{USER_SEGMENT}/{name}"),
      Scope::Post(id) => format!("/{POST_SEGMENT}/{id}"),
    }
  }
}

impl Endpoint {
  pub fn path(&self) -> String {
    match &self.page {
      Page::Home(_) => "/".to_owned(),
      Page::Community(name, _) => Scope::Community(name.clone()).path_prefix(),
      Page::User(name, _) => Scope::User(name.clone()).path_prefix(),
      Page::Post(id, _) => Scope::Post(id.clone()).path_prefix(),
      Page::Search(scope, _) => format!("{}/{SEARCH_SEGMENT}", scope.path_prefix()),
      Page::Login => format!("/{LOGIN_SEGMENT}"),
    }
  }

  pub fn query_params(&self) -> Vec<(String, String)> {
    let mut params = Vec::new();
    match &self.page {
      Page::Home(query) | Page::Community(_, query) => {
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
      }
      Page::Search(_, query) => {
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
      }
      Page::User(_, query) => {
        if let Some(value) = &query.page {
          append_vec_param(&mut params, PAGE_QUERY, value);
        }
        if let Some(value) = query.person_id {
          params.push((PERSON_ID_QUERY.into(), value.to_string()));
        }
      }
      Page::Post(_, query) => {
        if let Some(value) = &query.sort {
          append_json_param(&mut params, SORT_QUERY, value);
        }
      }
      Page::Login => {}
    }
    if let Some(value) = &self.error {
      params.push((ERROR_QUERY.into(), value.clone()));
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

pub trait SiteRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static;

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>;
}

pub struct HomeRoute;
pub struct CommunityRoute;
pub struct UserRoute;
pub struct PostRoute;
pub struct SearchRoute;
pub struct CommunitySearchRoute;
pub struct UserSearchRoute;
pub struct PostSearchRoute;
pub struct LoginRoute;

impl SiteRoute for HomeRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    StaticSegment(ROOT_SEGMENT)
  }

  fn endpoint<P, Q>(_: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Home(endpoint_listing_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for CommunityRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(COMMUNITY_SEGMENT), ParamSegment(NAME_PARAM))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Community(params(NAME_PARAM), endpoint_listing_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for UserRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(USER_SEGMENT), ParamSegment(NAME_PARAM))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::User(params(NAME_PARAM), endpoint_user_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for PostRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(POST_SEGMENT), ParamSegment(ID_PARAM))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Post(params(ID_PARAM), endpoint_post_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for SearchRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    StaticSegment(SEARCH_SEGMENT)
  }

  fn endpoint<P, Q>(_: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Search(Scope::Site, endpoint_search_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for CommunitySearchRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(COMMUNITY_SEGMENT), ParamSegment(NAME_PARAM), StaticSegment(SEARCH_SEGMENT))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Search(Scope::Community(params(NAME_PARAM)), endpoint_search_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for UserSearchRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(USER_SEGMENT), ParamSegment(NAME_PARAM), StaticSegment(SEARCH_SEGMENT))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Search(Scope::User(params(NAME_PARAM)), endpoint_search_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for PostSearchRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    (StaticSegment(POST_SEGMENT), ParamSegment(ID_PARAM), StaticSegment(SEARCH_SEGMENT))
  }

  fn endpoint<P, Q>(params: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Search(Scope::Post(params(ID_PARAM)), endpoint_search_query(&query)), error: query(ERROR_QUERY) }
  }
}

impl SiteRoute for LoginRoute {
  fn pattern() -> impl leptos_router::PossibleRouteMatch + Clone + Send + 'static {
    StaticSegment(LOGIN_SEGMENT)
  }

  fn endpoint<P, Q>(_: P, query: Q) -> Endpoint
  where
    P: Fn(&str) -> String,
    Q: Fn(&str) -> Option<String>,
  {
    Endpoint { page: Page::Login, error: query(ERROR_QUERY) }
  }
}

#[derive(Clone)]
struct EndpointContext(Memo<Endpoint>);

pub fn provide_endpoint<R: SiteRoute>() -> Memo<Endpoint> {
  let params = use_params_map();
  let search = use_location().search;
  let endpoint = Memo::new(move |_| {
    let params = params.get();
    let query: Vec<(String, String)> = serde_urlencoded::from_str(&search.get()).unwrap_or_default();
    R::endpoint(|key| params.get(key).unwrap_or_default(), |key| query.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone()))
  });
  provide_context(EndpointContext(endpoint));
  endpoint
}

pub fn use_endpoint() -> Memo<Endpoint> {
  expect_context::<EndpointContext>().0
}

pub fn routed<R: SiteRoute + 'static, V: IntoView + 'static>(view: fn() -> V) -> impl Fn() -> V + Clone + Send + 'static {
  move || {
    provide_endpoint::<R>();
    view()
  }
}

pub trait EndpointMemo {
  fn select<T: Send + Sync + PartialEq + 'static>(&self, read: impl Fn(&Endpoint) -> T + Send + Sync + 'static) -> Memo<T>;
}

impl EndpointMemo for Memo<Endpoint> {
  fn select<T: Send + Sync + PartialEq + 'static>(&self, read: impl Fn(&Endpoint) -> T + Send + Sync + 'static) -> Memo<T> {
    let endpoint = *self;
    Memo::new(move |_| endpoint.with(|endpoint| read(endpoint)))
  }
}

#[derive(Clone, Copy)]
pub struct Navigator {
  auth: Signal<Option<String>>,
  instance: Signal<Option<String>>,
}

pub fn use_navigator() -> Navigator {
  let ReadAuthCookie(auth) = expect_context::<ReadAuthCookie>();
  let ReadInstanceCookie(instance) = expect_context::<ReadInstanceCookie>();
  Navigator { auth, instance }
}

impl Navigator {
  pub fn go(&self, to: Endpoint) -> String {
    self.go_with(to, None, NavigateOptions::default(), true)
  }

  pub fn go_in(&self, to: Endpoint, scroll_element: Option<NodeRef<Div>>) -> String {
    self.go_with(to, scroll_element, NavigateOptions::default(), true)
  }

  pub fn paginate(&self, to: Endpoint) -> String {
    self.go_with(to, None, NavigateOptions { resolve: true, replace: true, scroll: false, state: State::default() }, false)
  }

  pub fn go_with(&self, to: Endpoint, scroll_element: Option<NodeRef<Div>>, options: NavigateOptions, reset_destination_scroll: bool) -> String {
    let url = to.url();

    #[cfg(not(feature = "ssr"))]
    {
      // if expect_context::<RwSignal<OnlineSetter>>().get_untracked().0 {
      #[cfg(feature = "hydrate")]
      self.evict_first_pages(&to);
      // }

      let destination_path = to.path();
      let destination_query = to.query_string();
      // log!("         ABOUT TO USE LOCATION: {destination_path}");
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

  #[cfg(feature = "hydrate")]
  fn evict_first_pages(&self, to: &Endpoint) {
    let auth = self.auth.get_untracked();
    let instance = self.instance.get_untracked();
    if let Page::Home(_) | Page::Community(_, _) = &to.page {
      let bans = to.bans();
      let form = GetPosts {
        type_: Some(to.list()),
        sort: Some(to.sort()),
        community_name: to.community_name().map(str::to_owned),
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
      let key = GetCacheKey::<GetPosts> { form, auth: auth.clone(), instance: instance.clone(), ban: bans.contains(&BanType::Ban) };
      expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<GetPosts>), (i64, LemmyAppResult<GetPostsResponse>)>>>().update(|cache| {
        cache.remove(&(0, key));
      });
    }
    if let Page::Search(scope, _) = &to.page {
      let person_id = to.person_id();
      let form = Search {
        q: to.search_term(),
        type_: Some(to.search_kind()),
        sort: Some(to.sort()),
        community_name: match scope {
          Scope::Community(name) if person_id.is_none() => Some(name.clone()),
          _ => None,
        },
        community_id: None,
        page: Some(1i64),
        limit: Some(50),
        creator_id: person_id.map(PersonId),
        listing_type: to.list_param(),
        post_title_only: None,
      };
      let key = GetCacheKey::<Search> { form, auth, instance, ban: false };
      expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<Search>), (i64, LemmyAppResult<SearchResponse>)>>>().update(|cache| {
        cache.remove(&(1, key));
      });
    }
  }
}
