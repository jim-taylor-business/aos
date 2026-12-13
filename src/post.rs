use crate::prelude::*;
use ev::MouseEvent;
#[cfg(not(feature = "ssr"))]
use leptos_use_intersection_observer::{UseIntersectionObserverOptions, use_intersection_observer_with_options};
#[cfg(not(feature = "ssr"))]
use leptos_use_scroll::{UseScrollOptions, UseScrollReturn, use_scroll_with_options};

#[component]
pub fn Post() -> impl IntoView {
  let _route_endpoint = InternalEndpoint::new(Post, InternalEndpointRoute::Post);
  let i18n = use_i18n();
  let ssr_site = expect_context::<Resource<(Result<GetSiteResponse, LemmyAppError>, bool)>>();
  let endpoint = use_internal_endpoint();

  let post_id = Signal::derive(move || endpoint.get().post_id().and_then(|id| id.parse::<i32>().ok()));
  let online = expect_context::<RwSignal<OnlineSetter>>();
  let ssr_sort = move || endpoint.get().post_query().and_then(|query| query.sort).unwrap_or(CommentSortType::Top);

  let reply_show = RwSignal::new(Some(false));
  let content = RwSignal::new(String::default());
  let loading = RwSignal::new(false);
  let error = RwSignal::new(None::<LemmyAppError>);

  let post_view = RwSignal::new(None::<GetPostResponse>);

  let ReadAuthCookie(get_auth_cookie) = expect_context::<ReadAuthCookie>();
  let ReadInstanceCookie(get_instance_cookie) = expect_context::<ReadInstanceCookie>();
  let response_cache = expect_context::<RwSignal<BTreeMap<(usize, GetCacheKey<GetPosts>), (i64, LemmyAppResult<GetPostsResponse>)>>>();
  let comments_response_cache = expect_context::<RwSignal<BTreeMap<GetCacheKey<GetComments>, (i64, LemmyAppResult<GetCommentsResponse>)>>>();
  let post_response_cache = expect_context::<RwSignal<BTreeMap<GetCacheKey<GetPost>, (i64, LemmyAppResult<GetPostResponse>)>>>();

  let post_resource = Resource::new(
    move || (post_id.get(), get_auth_cookie.get(), get_instance_cookie.get()),
    move |(id_string, auth, instance)| async move {
      #[cfg(feature = "ssr")]
      let inline_cache = true;
      #[cfg(not(feature = "ssr"))]
      let inline_cache = false;

      if let Some(id) = id_string {
        let form = GetPost { id: Some(PostId(id)), comment_id: None };
        let key = GetCacheKey::new(form.clone(), auth, instance);
        #[cfg(not(feature = "ssr"))]
        loading.set(true);
        let result = LemmyClient.get_post(key).await;
        match result {
          Ok(o) => Some(Ok((form, o, inline_cache))),
          Err(e) => Some(Err(e)),
        }
      } else {
        None
      }
    },
  );

  let comments_resource = Resource::new(
    move || (post_id.get(), ssr_sort(), get_auth_cookie.get(), get_instance_cookie.get()),
    move |(post_id, sort_type, auth, instance)| async move {
      #[cfg(feature = "ssr")]
      let inline_cache = true;
      #[cfg(not(feature = "ssr"))]
      let inline_cache = false;

      if let Some(id) = post_id {
        let form = GetComments {
          post_id: Some(PostId(id)),
          community_id: None,
          type_: None,
          sort: Some(sort_type),
          max_depth: Some(128),
          page: None,
          limit: None,
          community_name: None,
          parent_id: None,
          saved_only: None,
          disliked_only: None,
          liked_only: None,
        };
        let key = GetCacheKey::new(form.clone(), auth, instance);
        let result = LemmyClient.get_comments(key).await;
        match result {
          Ok(o) => Some((form, o, inline_cache)),
          Err(_e) => None,
        }
      } else {
        None
      }
    },
  );

  let on_scroll_element = NodeRef::<Div>::new();

  let _on_sort_click = move |s: CommentSortType| {
    move |_e: MouseEvent| {
      let mut destination = endpoint.get();
      if let InternalEndpointData::Post { query, .. } = &mut destination {
        query.sort = (s != CommentSortType::Top).then_some(s);
      }
      navigate_internal(InternalNavigation::new(destination), Some(on_scroll_element));
    }
  };

  let on_reply_click = move |e: MouseEvent| {
    e.prevent_default();
    spawn_local_scoped(async move {
      if let Some(id) = post_id.get() {
        loading.set(true);
        error.set(None);
        let form = CreateComment { content: content.get(), post_id: PostId(id), parent_id: None, language_id: None };
        let result = LemmyClient.reply_comment(form).await;
        match result {
          Ok(_o) => {
            comments_resource.refetch();
            reply_show.update(|b| {
              *b = b.map(|b| !b);
            });
            if let Ok(_c) = IndexedDb::del_comment_draft(id, Draft::Post).await {}
          }
          Err(e) => {
            error.set(Some(e));
          }
        }
        loading.set(false);
      }
    });
  };

  let _visibility_element = NodeRef::<Textarea>::new();

  let on_scroll = move |_e: Event| {
    #[cfg(not(feature = "ssr"))]
    if let Some(se) = on_scroll_element.get() {
      spawn_local_scoped(async move {
        let current_endpoint = endpoint.get();
        let _ = IndexedDb::save_scroll_position(current_endpoint.path(), current_endpoint.query_string(), se.scroll_left()).await;
      });
    }
  };

  #[cfg(not(feature = "ssr"))]
  {
    let UseScrollReturn { .. } = use_scroll_with_options(on_scroll_element, UseScrollOptions::default().on_scroll(on_scroll));
    let _ = use_intersection_observer_with_options(
      _visibility_element,
      move |_entries, _io| {
        if let Some(v) = _visibility_element.get() {
          let _ = v.focus();
        }
      },
      UseIntersectionObserverOptions::default(),
    );
  }

  #[cfg(not(feature = "ssr"))]
  let cancel_handle: RwSignal<Option<TimeoutHandle>> = RwSignal::new(None);

  let thumbnail = RwSignal::new(String::from(""));
  let ReadInstanceCookie(get_instance_cookie) = expect_context::<ReadInstanceCookie>();

  view! {
    <main class="flex flex-col">
      <TopNav scroll_element={on_scroll_element.into()} default_sort={SortType::TopAll.into()} post_view />
      <div class="flex flex-grow">
        <div
          on:wheel={handle_horizontal_scroll_wheel(on_scroll_element)}
          node_ref={on_scroll_element}
          class="gap-4 min-w-full sm:overflow-x-auto sm:overflow-y-hidden sm:absolute sm:px-4 sm:h-[calc(100%-4rem)] sm:columns-[23rem]"
          style="column-fill: auto"
        >
          <div>
            <Transition fallback={|| {}}>
              {move || {
                match post_resource.get() {
                  Some(Some(Err(LemmyAppError { error_type: LemmyAppErrorType::OfflineError, .. }))) => {
                    #[cfg(not(feature = "ssr"))] loading.set(false);
                    view! {
                      <Title text={move || t_string!(i18n, error_loading_post)} />
                      <Warning on_retry_click={move |_| {
                        post_resource.refetch();
                        comments_resource.refetch();
                      }} />
                    }
                      .into_any()
                  }
                  Some(Some(Err(e))) => {
                    #[cfg(not(feature = "ssr"))] loading.set(false);
                    view! {
                      <Title text={move || t_string!(i18n, error_loading_post)} />
                      <Error
                        description={t_string!(i18n, error_loading_post).to_string()}
                        error={e}
                        on_retry_click={move |_| {
                          post_resource.refetch();
                          comments_resource.refetch();
                        }}
                      />
                    }
                      .into_any()
                  }
                  Some(Some(Ok((form, response, inline_cache)))) => {
                    #[cfg(not(feature = "ssr"))]
                    {
                      let post_cache_key = GetCacheKey::new(form, get_auth_cookie.get_untracked(), get_instance_cookie.get_untracked());
                      let post_cache_value = response.clone();
                      spawn_local_scoped(async move {
                        if inline_cache {
                          let _ = IndexedDb::set::<GetCacheKey<GetPost>, GetPostResponse>(&post_cache_key, &post_cache_value).await;
                        }
                        post_response_cache
                          .update(move |rc| {
                            rc.insert(post_cache_key, (0, Ok(post_cache_value)));
                          });
                      });
                      let response_clone = response.clone();
                      let post_view = RwSignal::new(response_clone.post_view.clone());
                      spawn_local_scoped(async move {
                        response_cache
                          .update(|rc| {
                            rc.iter_mut()
                              .for_each(|((_, cache_key), (_, cached_result))| {
                                if let Ok(w) = cached_result {
                                  let id = post_view.get().post.id.0;
                                  for p in w.posts.iter_mut() {
                                    if p.post.id.0 == id {
                                      *p = post_view.get();
                                      let result_clone = w.clone();
                                      let cache_key = cache_key.clone();
                                      spawn_local_scoped(async move {
                                        if inline_cache {
                                          let _ = IndexedDb::set::<GetCacheKey<GetPosts>, GetPostsResponse>(&cache_key, &result_clone).await;
                                        }
                                      });
                                      break;
                                    }
                                  }
                                }
                              });
                          });
                      });
                    }
                    post_view.set(Some(response.clone()));
                    let post_response = Memo::new(move |_| response.clone());
                    let text = if let Some(b) = post_response.get().post_view.post.body.clone() {
                      if b.len() > 0 { Some(b) } else { post_response.get().post_view.post.embed_description.clone() }
                    } else {
                      None
                    };
                    let title = post_response.get().post_view.post.name.clone();
                    let title_encoded = markdown_to_html(&title, true);
                    let community_title = community_title_with_federation(
                      &post_response.get().post_view.community.name,
                      post_response.get().post_view.community.local,
                      post_response.get().post_view.community.actor_id.inner().host().map(|host| host.to_string()),
                    );
                    let community_title_encoded = html_escape::encode_safe(&community_title).to_string();
                    let community_path = Memo::new(move |_| {
                      let name = if post_response.get().post_view.community.local {
                        post_response.get().post_view.community.name.clone()
                      } else {
                        format!(
                          "{}@{}",
                          post_response.get().post_view.community.name,
                          post_response.get().post_view.community.actor_id.inner().host().unwrap().to_string(),
                        )
                      };
                      internal_navigation_url(&InternalNavigation::new(InternalEndpointData::Community { name, query: ListingQuery::default() }))
                    });

                    let a = post_response.get().post_view.creator.actor_id;
                    let u = post_response.get().post_view.creator.name;
                    let instance = get_instance_cookie.get_untracked();
                    let creator_name = federated_creator_handle(&u, a.domain().as_deref(), instance.as_deref());
                    let creator_name_encoded = html_escape::encode_safe(&creator_name).to_string();
                    let abbr_duration = relative_time(post_response.get().post_view.post.published.timestamp_millis());
                    let url = Memo::new(move |_| post_response.get().post_view.post.url);
                    let thumbnail_url = Memo::new(move |_| post_response.get().post_view.post.thumbnail_url);
                    let domain = Memo::new(move |_| {
                      external_host_attribution(
                        url.get().and_then(|url| url.inner().host_str().map(str::to_owned)),
                        get_instance_cookie.get(),
                      )
                    });
                    #[cfg(not(feature = "ssr"))] loading.set(false);
                    let languages = Memo::new(move |_| if let Some((Ok(GetSiteResponse { all_languages: l, .. }), _)) = ssr_site.get() { l } else { vec![] });

                    view! {
                      <Title text={post_response.get().post_view.post.name} />
                      <div class="px-4">
                        <PostToolbar post_view={post_response.get().post_view} reply_show content post_id />
                      </div>
                      <div class="mt-2 px-4">
                        <span
                          on:click={move |e: MouseEvent| {
                            if let Some(t) = e.target() {
                              if let Some(l) = t.dyn_ref::<HtmlAnchorElement>() {
                                if !l.host().eq(&window().location().host().unwrap_or("".to_owned())) {
                                  e.prevent_default();
                                  let _ = window().open_with_url_and_target(&l.href(), "_blank");
                                }
                              }
                            }
                          }}
                          lang={move || languages.get().get(post_response.get().post_view.post.language_id.0.abs() as usize).map(|l| if l.id.0 == 0 { "".into() } else { l.code.clone() } )}
                          class="overflow-y-auto text-3xl font-extrabold wrap-anywhere"
                          inner_html={title_encoded}
                        />
                        <span class="block pt-2 wrap-anywhere text-md">
                          <span>{abbr_duration}</span>
                          {t!(i18n, post_by)}
                          <A
                            href={move || {
                              internal_navigation_url(&InternalNavigation::new(
                                InternalEndpointData::User {
                                  name: creator_name.clone(),
                                  query: UserQuery {
                                    page: None,
                                    person_id: Some(post_response.get().post_view.creator.id.0),
                                    ..UserQuery::default()
                                  },
                                },
                              ))
                            }}
                            attr:class="inline wrap-anywhere hover:text-secondary"
                          >
                            <span class="overflow-y-auto" inner_html={creator_name_encoded} />
                          </A>
                          {t!(i18n, post_in)}
                          <a
                            class="inline wrap-anywhere hover:text-secondary"
                            href={community_path.get()}
                            on:click={move |e: MouseEvent| {
                              e.prevent_default();
                              let name = if post_response.get().post_view.community.local {
                                post_response.get().post_view.community.name.clone()
                              } else {
                                format!(
                                  "{}@{}",
                                  post_response.get().post_view.community.name,
                                  post_response.get().post_view.community.actor_id.inner().host().unwrap().to_string(),
                                )
                              };
                              navigate_internal(InternalNavigation::new(InternalEndpointData::Community { name, query: ListingQuery::default() }), None);
                            }}
                          >
                            <span lang={move || languages.get().get(post_response.get().post_view.post.language_id.0.abs() as usize).map(|l| if l.id.0 == 0 { "".into() } else { l.code.clone() } )} class="overflow-y-auto" inner_html={community_title_encoded} />
                          </a>
                          <span class="overflow-y-auto">{domain.get()}</span>
                        </span>
                      </div>
                      <a
                        class={move || { format!("float-left{}", if thumbnail_url.get().is_none() && url.get().is_none() { " hidden" } else { "" }) }}
                        target="_blank"
                        href={move || {
                          if let Some(d) = url.get() {
                            d.inner().to_string()
                          } else {
                            internal_navigation_url(&InternalNavigation::new(
                              InternalEndpointData::Post {
                                id: post_response.get().post_view.post.id.0.to_string(),
                                query: PostQuery::default(),
                              },
                            ))
                          }
                        }}
                      >
                        {move || {
                          if let Some(t) = thumbnail_url.get() {
                            let h = t.inner().to_string();
                            thumbnail.set(h);
                            view! {
                              <div class="my-3 px-4">
                                <div class="block">
                                  <img
                                    loading="lazy"
                                    class={move || { format!("w-auto{}", if thumbnail.get().eq(&"/lemmy.svg".to_owned()) { " h-16" } else { "" }) }}
                                    src={move || thumbnail.get()}
                                    on:error={move |_e| {
                                      thumbnail.set("/lemmy.svg".into());
                                    }}
                                  />
                                </div>
                              </div>
                            }
                              .into_any()
                          } else {
                            view! {
                              <div class="my-3 px-4">
                                <div class="block">
                                  <img class="h-16" src="/lemmy.svg" />
                                </div>
                              </div>
                            }
                              .into_any()
                          }
                        }}
                      </a>
                      {if let Some(ref content) = text {
                        let safe_html = markdown_to_html(content, true);
                        Some(
                          view! {
                            <div class="my-3 pr-4 pl-4 before:content-[''] before:block before:w-24 before:overflow-hidden">
                              <div
                                on:click={move |e: MouseEvent| {
                                  if let Some(t) = e.target() {
                                    if let Some(i) = t.dyn_ref::<HtmlImageElement>() {
                                      let _ = window().open_with_url_and_target(&i.src(), "_blank");
                                    } else if let Some(l) = t.dyn_ref::<HtmlAnchorElement>() {
                                      e.prevent_default();
                                      let _ = window().open_with_url_and_target(&l.href(), "_blank");
                                    }
                                  }
                                }}
                              >
                                <div lang={move || languages.get().get(post_response.get().post_view.post.language_id.0.abs() as usize).map(|l| if l.id.0 == 0 { "".into() } else { l.code.clone() } )} class="max-w-none prose overflow-clip" inner_html={safe_html} />
                              </div>
                            </div>
                          },
                        )
                      } else {
                        None
                      }}
                      <Transition fallback={|| {}}>
                        {move || {
                          match ssr_site.get() {
                            Some((Ok(s), _)) => {
                              {
                                let logged_in = Memo::new(move |_| { s.my_user.is_some() });
                                view! {
                                  <Show when={move || reply_show.get().unwrap_or(false)} fallback={|| {}}>
                                    <div class="pr-4 pl-4 mb-3 space-y-3 before:content-[''] before:block before:w-24 before:overflow-hidden">
                                      <div class="form-control">
                                        <textarea
                                          class="w-full h-24 text-base textarea textarea-bordered"
                                          placeholder={move || t_string!(i18n, comment_text)}
                                          prop:value={move || content.get()}
                                          node_ref={_visibility_element}
                                          on:wheel={move |e: WheelEvent| {
                                            e.stop_propagation();
                                          }}
                                          on:input={move |ev| {
                                            content.set(event_target_value(&ev));
                                            if let Some(id) = post_id.get() {
                                              spawn_local_scoped(async move {
                                                if let Ok(_c) = IndexedDb::set_comment_draft(id, Draft::Post, content.get()).await {}
                                              });
                                            }
                                          }}
                                        >
                                          {content.get_untracked()}
                                        </textarea>
                                      </div>
                                      <div class="form-control flex flex-wrap gap-3">
                                        <button
                                          on:click={on_reply_click}
                                          type="button"
                                          class={move || {
                                            format!(
                                              "btn btn-soft{}",
                                              if !logged_in.get() || !online.get().0 { " text-base-content/50" } else { " hover:bg-primary hover:text-primary-content" },
                                            )
                                          }}
                                          disabled={move || !logged_in.get() || !online.get().0}
                                        >
                                          {t!(i18n, comment_button)}
                                        </button>
                                        <button on:click={move |_| { reply_show.set(Some(false)); }} type="button" class="btn btn-soft hover:bg-base-200">
                                          {t!(i18n, cancel)}
                                        </button>
                                      </div>
                                    </div>
                                  </Show>
                                }
                              }
                                .into_any()
                            }
                            _ => view! {}.into_any(),
                          }
                        }}
                      </Transition>
                      <Show when={move || loading.get()} fallback={|| {}}>
                        {move || {
                          view! { <Info loading={loading.get()} /> }
                        }}
                      </Show>
                      <Show when={move || error.get().is_some()} fallback={|| {}}>
                        {move || {
                          view! {
                            <Error
                              description={t_string!(i18n, reply).to_string()}
                              error={error
                                .get()
                                .unwrap_or_else(|| LemmyAppError {
                                  error_type: LemmyAppErrorType::Unknown,
                                  content: t_string!(i18n, error_without_description).to_string(),
                                })}
                            />
                          }
                        }}
                      </Show>
                    }
                      .into_any()
                  }
                  Some(None) | None => view! {}.into_any(),
                }
              }}
              {move || {
                comments_resource
                  .get()
                  .unwrap_or(None)
                  .map(|(form, response, inline_cache)| {
                    #[cfg(not(feature = "ssr"))]
                    {
                      let comments_cache_key = GetCacheKey::new(form, get_auth_cookie.get_untracked(), get_instance_cookie.get_untracked());
                      let comments_cache_value = response.clone();
                      spawn_local_scoped(async move {
                        if inline_cache {
                          let _ = IndexedDb::set::<GetCacheKey<GetComments>, GetCommentsResponse>(&comments_cache_key, &comments_cache_value).await;
                        }
                        comments_response_cache
                          .update(move |rc| {
                            rc.insert(comments_cache_key, (0, Ok(comments_cache_value)));
                          });
                      });
                      let iw = window().inner_width().ok().map(|b| b.as_f64().unwrap_or(0.0)).unwrap_or(0.0);
                      if iw > 768f64 {
                        if let Some(c) = cancel_handle.get_untracked() {
                          c.clear();
                        }
                        cancel_handle
                          .set(
                            set_timeout_with_handle(
                                move || {
                                  if let Some(s) = on_scroll_element.get() {
                                    spawn_local_scoped(async move {
                                      if let Ok(Some(l)) =
                                        {
                                          let current_endpoint = endpoint.get();
                                          IndexedDb::get_scroll_position(current_endpoint.path(), current_endpoint.query_string()).await
                                        }
                                      {
                                        s.set_scroll_left(l);
                                      }
                                    });
                                  }
                                },
                                std::time::Duration::new(0, 0),
                              )
                              .ok(),
                          );
                      }
                    }
                    view! {
                      <div class="mt-3 w-full before:content-[''] before:block before:w-24 before:overflow-hidden">
                        <Comments comments={response.comments.into()} post_id />
                      </div>
                    }
                  })
              }}
            </Transition>
            {move || {
              view! { <Info loading={loading.get()} /> }
            }}
          </div>
        </div>
      </div>
    </main>
  }
}
