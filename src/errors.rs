use crate::prelude::*;
use core::num::ParseIntError;
use serde_urlencoded::ser;

pub type LemmyAppResult<T> = Result<T, LemmyAppError>;

#[derive(Default, strum_macros::Display, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "error", content = "message", rename_all = "snake_case")]
pub enum LemmyAppErrorType {
  #[default]
  Unknown,

  NotFound,
  InternalServerError,
  InternalClientError,
  ParamsError,
  OfflineError,

  ApiError(LemmyErrorType),

  EmptyUsername,
  EmptyPassword,
  MissingToken,

  MissingReason,
}

pub fn message_from_error(error: &LemmyAppError) -> String {
  let i18n = use_i18n();
  let s = match &error.error_type {
    LemmyAppErrorType::ApiError(error_type) => message_from_api_error(error_type),
    LemmyAppErrorType::EmptyUsername => t_string!(i18n, empty_username).to_string(),
    LemmyAppErrorType::EmptyPassword => t_string!(i18n, empty_password).to_string(),
    LemmyAppErrorType::MissingReason => t_string!(i18n, empty_reason).to_string(),
    LemmyAppErrorType::MissingToken => t_string!(i18n, missing_token).to_string(),
    LemmyAppErrorType::InternalServerError => t_string!(i18n, internal).to_string(),
    LemmyAppErrorType::InternalClientError => t_string!(i18n, internal_client).to_string(),
    LemmyAppErrorType::ParamsError => t_string!(i18n, invalid_parameters).to_string(),
    LemmyAppErrorType::NotFound => t_string!(i18n, not_found).to_string(),
    LemmyAppErrorType::OfflineError => t_string!(i18n, offline).to_string(),
    LemmyAppErrorType::Unknown => t_string!(i18n, unknown).to_string(),
  };
  // error!("{}\n{:#?}", s, error);
  s
}

fn message_from_api_error(error_type: &LemmyErrorType) -> String {
  let i18n = use_i18n();
  match error_type {
    LemmyErrorType::ReportReasonRequired => t_string!(i18n, api_report_reason_required).to_string(),
    LemmyErrorType::ReportTooLong => t_string!(i18n, api_report_too_long).to_string(),
    LemmyErrorType::NotAModerator | LemmyErrorType::NotAModOrAdmin | LemmyErrorType::NotHigherMod => {
      t_string!(i18n, api_moderator_permission).to_string()
    }
    LemmyErrorType::NotAnAdmin | LemmyErrorType::NotHigherAdmin => t_string!(i18n, api_admin_permission).to_string(),
    LemmyErrorType::CantBlockYourself => t_string!(i18n, api_cant_block_self).to_string(),
    LemmyErrorType::CantBlockAdmin => t_string!(i18n, api_cant_block_admin).to_string(),
    LemmyErrorType::CouldntUpdateUser => t_string!(i18n, api_user_update_failed).to_string(),
    LemmyErrorType::PasswordsDoNotMatch => t_string!(i18n, api_passwords_mismatch).to_string(),
    LemmyErrorType::EmailNotVerified => t_string!(i18n, api_email_not_verified).to_string(),
    LemmyErrorType::EmailRequired | LemmyErrorType::MissingAnEmail => t_string!(i18n, api_email_required).to_string(),
    LemmyErrorType::CouldntUpdateComment => t_string!(i18n, api_comment_update_failed).to_string(),
    LemmyErrorType::CouldntUpdatePrivateMessage => t_string!(i18n, api_private_message_update_failed).to_string(),
    LemmyErrorType::CannotLeaveAdmin => t_string!(i18n, api_admin_cannot_leave).to_string(),
    LemmyErrorType::NoLinesInHtml => t_string!(i18n, api_html_no_text).to_string(),
    LemmyErrorType::SiteMetadataPageIsNotDoctypeHtml => t_string!(i18n, api_invalid_site_html).to_string(),
    LemmyErrorType::PictrsResponseError(_) | LemmyErrorType::PictrsPurgeResponseError(_) => t_string!(i18n, api_image_service_error).to_string(),
    LemmyErrorType::PictrsCachingDisabled => t_string!(i18n, api_image_cache_disabled).to_string(),
    LemmyErrorType::ImageUrlMissingPathSegments | LemmyErrorType::ImageUrlMissingLastPathSegment => {
      t_string!(i18n, api_image_url_incomplete).to_string()
    }
    LemmyErrorType::PictrsApiKeyNotProvided => t_string!(i18n, api_image_service_key_missing).to_string(),
    LemmyErrorType::NoContentTypeHeader => t_string!(i18n, api_content_type_missing).to_string(),
    LemmyErrorType::NotAnImageType => t_string!(i18n, api_file_not_image).to_string(),
    LemmyErrorType::NoAdmins => t_string!(i18n, api_no_admins).to_string(),
    LemmyErrorType::NotTopAdmin => t_string!(i18n, api_top_admin_required).to_string(),
    LemmyErrorType::NotTopMod => t_string!(i18n, api_top_moderator_required).to_string(),
    LemmyErrorType::NotLoggedIn => t_string!(i18n, api_login_required).to_string(),
    LemmyErrorType::SiteBan | LemmyErrorType::Banned => t_string!(i18n, api_banned_site).to_string(),
    LemmyErrorType::Deleted => t_string!(i18n, api_item_deleted).to_string(),
    LemmyErrorType::BannedFromCommunity | LemmyErrorType::PersonIsBannedFromCommunity => t_string!(i18n, api_banned_community).to_string(),
    LemmyErrorType::CouldntFindCommunity => t_string!(i18n, api_community_not_found).to_string(),
    LemmyErrorType::CouldntFindPerson => t_string!(i18n, api_user_not_found).to_string(),
    LemmyErrorType::CouldntFindComment | LemmyErrorType::CouldntFindCommentReply => t_string!(i18n, api_comment_not_found).to_string(),
    LemmyErrorType::CouldntFindCommentReport => t_string!(i18n, api_comment_report_not_found).to_string(),
    LemmyErrorType::CouldntFindPostReport => t_string!(i18n, api_post_report_not_found).to_string(),
    LemmyErrorType::CouldntFindPrivateMessageReport => t_string!(i18n, api_private_message_report_not_found).to_string(),
    LemmyErrorType::CouldntFindLocalUser => t_string!(i18n, api_local_user_not_found).to_string(),
    LemmyErrorType::CouldntFindPersonMention => t_string!(i18n, api_mention_not_found).to_string(),
    LemmyErrorType::CouldntFindRegistrationApplication => t_string!(i18n, api_registration_not_found).to_string(),
    LemmyErrorType::CouldntFindPrivateMessage => t_string!(i18n, api_private_message_not_found).to_string(),
    LemmyErrorType::CouldntFindActivity => t_string!(i18n, api_activity_not_found).to_string(),
    LemmyErrorType::CouldntFindPost => t_string!(i18n, api_post_not_found).to_string(),
    LemmyErrorType::CouldntFindObject => t_string!(i18n, api_object_not_found).to_string(),
    LemmyErrorType::PersonIsBlocked => t_string!(i18n, api_user_blocked).to_string(),
    LemmyErrorType::CommunityIsBlocked => t_string!(i18n, api_community_blocked).to_string(),
    LemmyErrorType::InstanceIsBlocked => t_string!(i18n, api_instance_blocked).to_string(),
    LemmyErrorType::DownvotesAreDisabled => t_string!(i18n, api_downvotes_disabled).to_string(),
    LemmyErrorType::InstanceIsPrivate => t_string!(i18n, api_instance_private).to_string(),
    LemmyErrorType::InvalidPassword => t_string!(i18n, api_password_invalid).to_string(),
    LemmyErrorType::SiteDescriptionLengthOverflow => t_string!(i18n, api_site_description_too_long).to_string(),
    LemmyErrorType::HoneypotFailed => t_string!(i18n, api_verification_failed).to_string(),
    LemmyErrorType::RegistrationApplicationIsPending => t_string!(i18n, api_registration_pending).to_string(),
    LemmyErrorType::Locked | LemmyErrorType::PostIsLocked => t_string!(i18n, api_item_locked).to_string(),
    LemmyErrorType::CouldntCreateComment => t_string!(i18n, api_comment_create_failed).to_string(),
    LemmyErrorType::MaxCommentDepthReached => t_string!(i18n, api_comment_depth_exceeded).to_string(),
    LemmyErrorType::NoCommentEditAllowed => t_string!(i18n, api_comment_edit_forbidden).to_string(),
    LemmyErrorType::OnlyAdminsCanCreateCommunities => t_string!(i18n, api_admin_create_community_only).to_string(),
    LemmyErrorType::CommunityAlreadyExists => t_string!(i18n, api_community_already_exists).to_string(),
    LemmyErrorType::LanguageNotAllowed => t_string!(i18n, api_language_not_allowed).to_string(),
    LemmyErrorType::OnlyModsCanPostInCommunity => t_string!(i18n, api_moderator_post_only).to_string(),
    LemmyErrorType::CouldntUpdatePost => t_string!(i18n, api_post_update_failed).to_string(),
    LemmyErrorType::NoPostEditAllowed => t_string!(i18n, api_post_edit_forbidden).to_string(),
    LemmyErrorType::EditPrivateMessageNotAllowed => t_string!(i18n, api_private_message_edit_forbidden).to_string(),
    LemmyErrorType::SiteAlreadyExists => t_string!(i18n, api_site_already_exists).to_string(),
    LemmyErrorType::ApplicationQuestionRequired => t_string!(i18n, api_application_answer_required).to_string(),
    LemmyErrorType::InvalidDefaultPostListingType => t_string!(i18n, api_default_listing_invalid).to_string(),
    LemmyErrorType::RegistrationClosed => t_string!(i18n, api_registration_closed).to_string(),
    LemmyErrorType::RegistrationApplicationAnswerRequired => t_string!(i18n, api_registration_answer_required).to_string(),
    LemmyErrorType::EmailAlreadyExists => t_string!(i18n, api_email_already_exists).to_string(),
    LemmyErrorType::FederationForbiddenByStrictAllowList | LemmyErrorType::FederationDisabledByStrictAllowList => {
      t_string!(i18n, api_federation_allow_list).to_string()
    }
    LemmyErrorType::ObjectIsNotPublic => t_string!(i18n, api_object_not_public).to_string(),
    LemmyErrorType::InvalidCommunity => t_string!(i18n, api_community_invalid).to_string(),
    LemmyErrorType::CannotCreatePostOrCommentInDeletedOrRemovedCommunity => t_string!(i18n, api_community_removed_posting_forbidden).to_string(),
    LemmyErrorType::CannotReceivePage => t_string!(i18n, api_page_receive_failed).to_string(),
    LemmyErrorType::NewPostCannotBeLocked => t_string!(i18n, api_new_post_cannot_lock).to_string(),
    LemmyErrorType::OnlyLocalAdminCanRemoveCommunity | LemmyErrorType::OnlyLocalAdminCanRestoreCommunity => {
      t_string!(i18n, api_local_admin_community_only).to_string()
    }
    LemmyErrorType::NoIdGiven => t_string!(i18n, api_item_id_required).to_string(),
    LemmyErrorType::IncorrectLogin => return t_string!(i18n, invalid_login).to_string(),
    LemmyErrorType::InvalidQuery => t_string!(i18n, api_search_query_invalid).to_string(),
    LemmyErrorType::ObjectNotLocal => t_string!(i18n, api_object_not_local).to_string(),
    LemmyErrorType::PersonIsBannedFromSite(_) => t_string!(i18n, api_banned_site).to_string(),
    LemmyErrorType::InvalidVoteValue => t_string!(i18n, api_vote_invalid).to_string(),
    LemmyErrorType::PageDoesNotSpecifyCreator => t_string!(i18n, api_page_creator_missing).to_string(),
    LemmyErrorType::NoEmailSetup => t_string!(i18n, api_email_not_configured).to_string(),
    LemmyErrorType::LocalSiteNotSetup => t_string!(i18n, api_instance_not_configured).to_string(),
    LemmyErrorType::EmailSmtpServerNeedsAPort => t_string!(i18n, api_email_server_port_required).to_string(),
    LemmyErrorType::RateLimitError => t_string!(i18n, api_rate_limited).to_string(),
    LemmyErrorType::InvalidName => t_string!(i18n, api_name_invalid).to_string(),
    LemmyErrorType::InvalidDisplayName => t_string!(i18n, api_display_name_invalid).to_string(),
    LemmyErrorType::InvalidMatrixId => t_string!(i18n, api_matrix_id_invalid).to_string(),
    LemmyErrorType::InvalidPostTitle => t_string!(i18n, api_post_title_invalid).to_string(),
    LemmyErrorType::InvalidBodyField => t_string!(i18n, api_content_invalid).to_string(),
    LemmyErrorType::BioLengthOverflow => t_string!(i18n, api_bio_too_long).to_string(),
    LemmyErrorType::AltTextLengthOverflow => t_string!(i18n, api_alt_text_too_long).to_string(),
    LemmyErrorType::MissingTotpToken | LemmyErrorType::MissingTotpSecret => t_string!(i18n, api_totp_required).to_string(),
    LemmyErrorType::IncorrectTotpToken => t_string!(i18n, api_totp_incorrect).to_string(),
    LemmyErrorType::CouldntParseTotpSecret => t_string!(i18n, api_totp_secret_invalid).to_string(),
    LemmyErrorType::CouldntGenerateTotp => t_string!(i18n, api_totp_generation_failed).to_string(),
    LemmyErrorType::TotpAlreadyEnabled => t_string!(i18n, api_totp_already_enabled).to_string(),
    LemmyErrorType::CouldntLikeComment | LemmyErrorType::CouldntLikePost => t_string!(i18n, api_vote_save_failed).to_string(),
    LemmyErrorType::CouldntSaveComment => t_string!(i18n, api_comment_save_failed).to_string(),
    LemmyErrorType::CouldntCreateReport => t_string!(i18n, api_report_create_failed).to_string(),
    LemmyErrorType::CouldntResolveReport => t_string!(i18n, api_report_resolve_failed).to_string(),
    LemmyErrorType::CommunityModeratorAlreadyExists => t_string!(i18n, api_moderator_already_exists).to_string(),
    LemmyErrorType::CommunityUserAlreadyBanned => t_string!(i18n, api_user_already_banned_community).to_string(),
    LemmyErrorType::CommunityBlockAlreadyExists => t_string!(i18n, api_community_already_blocked).to_string(),
    LemmyErrorType::CommunityFollowerAlreadyExists => t_string!(i18n, api_already_following_community).to_string(),
    LemmyErrorType::CouldntUpdateCommunityHiddenStatus => t_string!(i18n, api_community_visibility_update_failed).to_string(),
    LemmyErrorType::PersonBlockAlreadyExists => t_string!(i18n, api_user_already_blocked).to_string(),
    LemmyErrorType::UserAlreadyExists => t_string!(i18n, api_username_already_exists).to_string(),
    LemmyErrorType::TokenNotFound => t_string!(i18n, api_token_not_found).to_string(),
    LemmyErrorType::CouldntSavePost => t_string!(i18n, api_post_save_failed).to_string(),
    LemmyErrorType::CouldntMarkPostAsRead => t_string!(i18n, api_post_mark_read_failed).to_string(),
    LemmyErrorType::CouldntHidePost => t_string!(i18n, api_post_hide_failed).to_string(),
    LemmyErrorType::CouldntUpdateCommunity => t_string!(i18n, api_community_update_failed).to_string(),
    LemmyErrorType::CouldntUpdateReplies => t_string!(i18n, api_reply_settings_update_failed).to_string(),
    LemmyErrorType::CouldntUpdatePersonMentions => t_string!(i18n, api_mention_settings_update_failed).to_string(),
    LemmyErrorType::PostTitleTooLong => t_string!(i18n, api_post_title_too_long).to_string(),
    LemmyErrorType::CouldntCreatePost => t_string!(i18n, api_post_create_failed).to_string(),
    LemmyErrorType::CouldntCreatePrivateMessage => t_string!(i18n, api_private_message_create_failed).to_string(),
    LemmyErrorType::CouldntUpdatePrivate => t_string!(i18n, api_private_message_settings_update_failed).to_string(),
    LemmyErrorType::SystemErrLogin => t_string!(i18n, api_login_service_error).to_string(),
    LemmyErrorType::CouldntSetAllRegistrationsAccepted => t_string!(i18n, api_registration_settings_update_failed).to_string(),
    LemmyErrorType::CouldntSetAllEmailVerified => t_string!(i18n, api_email_settings_update_failed).to_string(),
    LemmyErrorType::BlockedUrl => t_string!(i18n, api_url_blocked).to_string(),
    LemmyErrorType::CouldntGetComments => t_string!(i18n, api_comments_load_failed).to_string(),
    LemmyErrorType::CouldntGetPosts => t_string!(i18n, api_posts_load_failed).to_string(),
    LemmyErrorType::InvalidUrl => t_string!(i18n, api_url_invalid).to_string(),
    LemmyErrorType::EmailSendFailed => t_string!(i18n, api_email_send_failed).to_string(),
    LemmyErrorType::Slurs => t_string!(i18n, api_prohibited_language).to_string(),
    LemmyErrorType::RegistrationDenied(_) => t_string!(i18n, api_registration_denied).to_string(),
    LemmyErrorType::FederationDisabled => t_string!(i18n, api_federation_disabled).to_string(),
    LemmyErrorType::DomainBlocked(_) => t_string!(i18n, api_domain_blocked).to_string(),
    LemmyErrorType::DomainNotInAllowList(_) => t_string!(i18n, api_domain_not_allowed).to_string(),
    LemmyErrorType::SiteNameRequired => t_string!(i18n, api_site_name_required).to_string(),
    LemmyErrorType::SiteNameLengthOverflow => t_string!(i18n, api_site_name_too_long).to_string(),
    LemmyErrorType::PermissiveRegex => t_string!(i18n, api_regex_too_permissive).to_string(),
    LemmyErrorType::InvalidRegex => t_string!(i18n, api_regex_invalid).to_string(),
    LemmyErrorType::CaptchaIncorrect => t_string!(i18n, api_captcha_incorrect).to_string(),
    LemmyErrorType::CouldntCreateAudioCaptcha => t_string!(i18n, api_audio_captcha_failed).to_string(),
    LemmyErrorType::InvalidUrlScheme => t_string!(i18n, api_url_scheme_invalid).to_string(),
    LemmyErrorType::ContradictingFilters => t_string!(i18n, api_filters_contradict).to_string(),
    LemmyErrorType::InstanceBlockAlreadyExists => t_string!(i18n, api_instance_already_blocked).to_string(),
    LemmyErrorType::TooManyItems => t_string!(i18n, api_too_many_items).to_string(),
    LemmyErrorType::CommunityHasNoFollowers => t_string!(i18n, api_community_no_followers).to_string(),
    LemmyErrorType::BanExpirationInPast => t_string!(i18n, api_ban_expiration_past).to_string(),
    LemmyErrorType::InvalidUnixTime => t_string!(i18n, api_timestamp_invalid).to_string(),
    LemmyErrorType::InvalidBotAction => t_string!(i18n, api_bot_action_invalid).to_string(),
    LemmyErrorType::CantBlockLocalInstance => t_string!(i18n, api_cant_block_own_instance).to_string(),
    LemmyErrorType::UrlWithoutDomain => t_string!(i18n, api_url_domain_missing).to_string(),
    LemmyErrorType::InboxTimeout => t_string!(i18n, api_inbox_timeout).to_string(),
    LemmyErrorType::Unknown(_) => return t_string!(i18n, unknown).to_string(),
    LemmyErrorType::CantDeleteSite => t_string!(i18n, api_site_delete_forbidden).to_string(),
    LemmyErrorType::UrlLengthOverflow => t_string!(i18n, api_url_too_long).to_string(),
    _ => t_string!(i18n, unknown).to_string(),
  }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct LemmyAppError {
  pub error_type: LemmyAppErrorType,
  pub content: String,
}

impl serde::ser::StdError for LemmyAppError {}

impl core::fmt::Debug for LemmyAppError {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("debug LemmyAppError").field("error_type", &self.error_type).field("content", &self.content).finish()
  }
}

impl core::fmt::Display for LemmyAppError {
  fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
    match &self.error_type {
      LemmyAppErrorType::ApiError(inner) => {
        write!(f, "{{\"error_type\":{{\"{}\": {}}}}}", &self.error_type, serde_json::to_string(inner).unwrap_or("".to_owned()))
      }
      _ => {
        write!(f, "{{\"error_type\":\"{}\"}}", &self.error_type)
      }
    }
  }
}

impl From<LemmyErrorType> for LemmyAppError {
  fn from(error_type: LemmyErrorType) -> Self {
    LemmyAppError { error_type: LemmyAppErrorType::ApiError(error_type.clone()), content: format!("{:#?}", error_type) }
  }
}

impl From<LemmyAppErrorType> for LemmyAppError {
  fn from(error_type: LemmyAppErrorType) -> Self {
    LemmyAppError { error_type, content: "".to_owned() }
  }
}

impl From<ser::Error> for LemmyAppError {
  fn from(value: ser::Error) -> Self {
    Self { error_type: LemmyAppErrorType::InternalServerError, content: format!("{:#?}", value) }
  }
}

impl From<serde_json::error::Error> for LemmyAppError {
  fn from(value: serde_json::error::Error) -> Self {
    Self { error_type: LemmyAppErrorType::InternalServerError, content: format!("{:#?}", value) }
  }
}

impl From<ParseIntError> for LemmyAppError {
  fn from(value: ParseIntError) -> Self {
    Self { error_type: LemmyAppErrorType::ParamsError, content: format!("{:#?}", value) }
  }
}

impl From<web_sys::wasm_bindgen::JsValue> for LemmyAppError {
  fn from(value: web_sys::wasm_bindgen::JsValue) -> Self {
    Self { error_type: LemmyAppErrorType::InternalClientError, content: format!("{:#?}", value) }
  }
}

#[cfg(not(feature = "ssr"))]
impl From<gloo_net::Error> for LemmyAppError {
  fn from(value: gloo_net::Error) -> Self {
    Self { error_type: LemmyAppErrorType::InternalServerError, content: format!("{:#?}", value) }
  }
}

#[cfg(feature = "ssr")]
impl From<core::str::Utf8Error> for LemmyAppError {
  fn from(value: core::str::Utf8Error) -> Self {
    Self { error_type: LemmyAppErrorType::InternalServerError, content: format!("{:#?}", value) }
  }
}

#[cfg(feature = "ssr")]
impl From<ServerFnError> for LemmyAppError {
  fn from(value: ServerFnError) -> Self {
    Self { error_type: LemmyAppErrorType::InternalServerError, content: format!("{:#?}", value) }
  }
}

#[cfg(feature = "ssr")]
impl From<LemmyAppErrorType> for ServerFnError {
  fn from(value: LemmyAppErrorType) -> Self {
    Self::ServerError(format!("{:#?}", value))
  }
}

#[component]
pub fn Error(
  #[prop(optional, into)] get_url: Option<bool>,
  #[prop(optional, into)] description: Option<String>,
  error: LemmyAppError,
  #[prop(optional, into)] on_retry_click: Option<Callback<MouseEvent>>,
) -> impl IntoView {
  let i18n = use_i18n();
  let location = use_location();
  let current_url = move || {
    let pathname = location.pathname.get();
    let search = location.search.get();
    if search.is_empty() { pathname } else { format!("{pathname}?{search}") }
  };
  // error!("{:#?}", error);
  let error_message = message_from_error(&error);
  view! {
    <div class="py-4 px-8 break-inside-avoid">
      <div class="flex alert alert-error alert-soft">
        <details class="w-full min-w-0">
          <summary class="flex justify-between items-center list-none">
            <span class="flex flex-col">
              <span>{description.map(|description| format!("{description} - "))}{error_message}</span>
            </span>
            {if let Some(o) = on_retry_click {
              {
                if let Some(true) = get_url {
                  view! {
                    <a
                      href={current_url}
                      on:click={move |e: MouseEvent| {
                        e.prevent_default();
                        o.run(e);
                      }}
                      class="btn btn-sm"
                    >
                      {t!(i18n, retry)}
                    </a>
                  }
                    .into_any()
                } else {
                  view! {
                    <span
                      on:click={move |e: MouseEvent| {
                        e.prevent_default();
                        o.run(e);
                      }}
                      class="btn btn-sm"
                    >
                      {t!(i18n, retry)}
                    </span>
                  }
                    .into_any()
                }
              }
            } else {
              {
                if let Some(true) = get_url {
                  view! {
                    <a
                      href={current_url}
                      class="btn btn-sm"
                    >
                      {t!(i18n, retry)}
                    </a>
                  }
                    .into_any()
                } else {
                  view! {}.into_any()
                }
              }
            }}
          </summary>
          <div class="mt-2 overflow-auto">
            <pre>{format!("{:#?}", error.error_type)}</pre>
            <pre>{error.content}</pre>
          </div>
        </details>
      </div>
    </div>
  }
  .into_any()
}
