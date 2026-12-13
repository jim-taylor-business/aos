use crate::prelude::*;

fn validate_login(form: &Login) -> Option<LemmyAppErrorType> {
  if form.username_or_email.len() == 0 {
    return Some(LemmyAppErrorType::EmptyUsername);
  }
  if form.password.len() == 0 {
    return Some(LemmyAppErrorType::EmptyPassword);
  }
  None
}

async fn try_login(form: Login) -> Result<LoginResponse, LemmyAppError> {
  let val = validate_login(&form);
  match val {
    None => {
      let result = LemmyClient.login(form).await;
      match result {
        Ok(LoginResponse { ref jwt, .. }) => {
          if let Some(_jwt_string) = jwt {
            result
          } else {
            Err(LemmyAppError { error_type: LemmyAppErrorType::MissingToken, content: format!("{:#?}", LemmyAppErrorType::MissingToken) })
          }
        }
        Err(e) => Err(e),
      }
    }
    Some(e) => Err(LemmyAppError { error_type: e.clone(), content: format!("{:#?}", e) }),
  }
}

#[server]
pub async fn login_fn(username_or_email: String, password: String, uri: String) -> Result<(), ServerFnError> {
  provide_cookies();
  use leptos_axum::redirect;
  let req = Login { username_or_email: username_or_email.into(), password: password.into(), totp_2fa_token: None };
  let result = try_login(req).await;
  match result {
    Ok(LoginResponse { jwt, .. }) => {
      let response = expect_context::<leptos_axum::ResponseOptions>();
      let _ = set_response_cookie(&response, "jwt", jwt.unwrap_or_default().into_inner());
      if let Ok(endpoint) = serde_json::from_str::<InternalEndpointData>(&uri)
        && !matches!(&endpoint, InternalEndpointData::Other { .. })
      {
        redirect(&endpoint.url());
      } else {
        redirect(&InternalEndpointData::Home { query: ListingQuery::default() }.url());
      }
      Ok(())
    }
    Err(e) => {
      redirect(&InternalEndpointData::Login { query: LoginQuery { error: Some(serde_json::to_string(&e)?) } }.url());
      Ok(())
    }
  }
}

#[component]
pub fn LoginForm() -> impl IntoView {
  let i18n = use_i18n();
  let endpoint = use_internal_endpoint();
  let name = RwSignal::new(String::new());
  let password = RwSignal::new(String::new());
  let login = ServerAction::<LoginFn>::new();
  let username_validation = RwSignal::new("".to_owned());
  let password_validation = RwSignal::new("".to_owned());
  let error = RwSignal::new(None::<LemmyAppError>);
  let ssr_error = move || endpoint.get().error_query().map(str::to_owned);
  let ssr_site = expect_context::<Resource<(Result<GetSiteResponse, LemmyAppError>, bool)>>();

  #[cfg(feature = "ssr")]
  let passed = RwSignal::new(use_context::<PassedUrl>().unwrap_or_default());
  #[cfg(not(feature = "ssr"))]
  let passed = RwSignal::new(expect_context::<RwSignal<PassedUrl>>().get());

  if let Some(e) = ssr_error() {
    let le = serde_json::from_str::<LemmyAppError>(&e[..]);

    match le {
      Ok(e) => {
        match &e.error_type {
          LemmyAppErrorType::EmptyUsername => username_validation.set("input-error".to_owned()),
          LemmyAppErrorType::EmptyPassword => password_validation.set("input-error".to_owned()),
          _ => {}
        }
        error.set(Some(e));
      }
      Err(_) => {}
    }
  }

  let on_login_submit = move |e: MouseEvent| {
    e.prevent_default();
    error.set(None);
    password_validation.set("".to_owned());
    username_validation.set("".to_owned());
    spawn_local_scoped(async move {
      let req = Login { username_or_email: name.get().into(), password: password.get().into(), totp_2fa_token: None };
      let result = try_login(req.clone()).await;
      match result {
        Ok(LoginResponse { jwt: Some(jwt), .. }) => {
          let WriteAuthCookie(set_auth_cookie) = expect_context::<WriteAuthCookie>();
          set_auth_cookie.set(Some(jwt.clone().into_inner()));
          ssr_site.refetch();
          if let PassedUrl(Some(endpoint)) = passed.get() {
            navigate_internal(InternalNavigation::new(endpoint), None);
          } else {
            navigate_internal(InternalNavigation::new(InternalEndpointData::Home { query: ListingQuery::default() }), None);
          }
        }
        Ok(LoginResponse { jwt: None, .. }) => {
          error.set(Some(LemmyAppError { error_type: LemmyAppErrorType::MissingToken, content: "".to_owned() }));
        }
        Err(e) => {
          password_validation.set("".to_owned());
          username_validation.set("".to_owned());
          match &e {
            LemmyAppError { error_type: LemmyAppErrorType::EmptyUsername, .. } => {
              username_validation.set("input-error".to_owned());
            }
            LemmyAppError { error_type: LemmyAppErrorType::EmptyPassword, .. } => {
              password_validation.set("input-error".to_owned());
            }
            _ => {}
          }
          error.set(Some(e));
        }
      }
    });
  };

  view! {
    <div>
      <ActionForm attr:class="space-y-3" action={login}>
        <input
          type="hidden"
          name="uri"
          value={move || {
            serde_json::to_string(&if let PassedUrl(Some(endpoint)) = passed.get() {
              endpoint
            } else {
              InternalEndpointData::Home { query: ListingQuery::default() }
            })
            .expect("internal endpoints are serializable")
          }}
        />
        <TextInput
          id="username"
          autocomplete="username"
          name="username_or_email"
          validation_class={username_validation.into()}
          input_value={name}
          label={move || t_string!(i18n, username)}
        />
        <TextInput
          id="password"
          name="password"
          autocomplete="current-password"
          validation_class={password_validation.into()}
          input_value={password}
          input_type={InputType::Password}
          label={move || t_string!(i18n, password)}
        />
        <button class="btn btn-soft hover:bg-primary hover:text-primary-content" on:click={on_login_submit} type="submit">
          {t!(i18n, login)}
        </button>
        <Show when={move || error.get().is_some()} fallback={|| {}}>
          {move || {
            let current_error = error.get().unwrap_or_else(|| LemmyAppError {
              error_type: LemmyAppErrorType::Unknown,
              content: t_string!(i18n, error_without_description).to_string(),
            });
            let description = message_from_error(&current_error);
            view! {
              <Error description={description} error={current_error} />
            }
          }}
        </Show>
      </ActionForm>
    </div>
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputType {
  Text,
  Password,
}

#[component]
pub fn TextInput(
  #[prop(optional)] disabled: MaybeProp<bool>,
  #[prop(optional)] required: MaybeProp<bool>,
  #[prop(into)] id: TextProp,
  #[prop(into)] name: TextProp,
  #[prop(optional, into)] autocomplete: TextProp,
  #[prop(into)] label: TextProp,
  #[prop(into)] input_value: RwSignal<String>,
  #[prop(default = InputType::Text)] input_type: InputType,
  #[prop(optional)] validation_class: Signal<String>,
) -> impl IntoView {
  let show_password = RwSignal::new(false);
  let eye_icon = Signal::derive(move || if show_password.get() { Icon::EyeSlash } else { Icon::Eye });

  view! {
    <label class="flex relative gap-2 items-center">
      <input
        type={move || { if input_type == InputType::Text || show_password.get() { "text" } else { "password" } }}
        id={id}
        autocomplete={autocomplete}
        class={move || { format!("input input-bordered p-4 grow {}", validation_class.get()) }}
        placeholder={move || label.get()}
        name={move || name.get()}
        disabled={move || disabled.get().unwrap_or(false)}
        required={move || required.get().unwrap_or(false)}
        on:input={move |e| {
          input_value.set(event_target_value(&e));
        }}
      />
      <Show when={move || input_type == InputType::Password}>
        <button
          type="button"
          class="absolute bottom-2 btn btn-ghost btn-sm btn-circle end-1 text-accent"
          on:click={move |_| show_password.update(|p| *p = !*p)}
        >
          <Icon icon={eye_icon} />
        </button>
      </Show>
    </label>
  }
}

#[component]
pub fn Login() -> impl IntoView {
  let _endpoint = InternalEndpoint::new(Login, InternalEndpointRoute::Login);
  let i18n = use_i18n();
  let ReadThemeCookie(get_theme_cookie) = expect_context::<ReadThemeCookie>();
  let on_scroll_element = NodeRef::<Div>::new();

  view! {
    <div class="flex flex-col min-h-screen" data-theme={move || get_theme_cookie.get()}>
      <main class="flex flex-col">
        <TopNav scroll_element={on_scroll_element.into()} />
        <div class="flex flex-grow">
          <div
            node_ref={on_scroll_element}
            class="min-w-full sm:overflow-x-auto sm:overflow-y-hidden sm:absolute sm:px-4 gap-4{} sm:h-[calc(100%-4rem)] sm:columns-[23rem]"
            style="column-fill: auto"
          >
            <Title text={move || t_string!(i18n, login)} />
            <div class="p-3 mx-auto max-w-screen-md">
              <LoginForm />
            </div>
          </div>
        </div>
      </main>
    </div>
  }
}
