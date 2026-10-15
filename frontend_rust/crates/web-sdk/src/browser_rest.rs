use crate::transport::TransportError;
use contracts::chat::ChatMessageListResponse;
use contracts::documents::{CreateDocumentUploadResponse, SessionFilesResponse};
use contracts::workspaces::{ChatSession, ChatSessionListResponse};

#[cfg(target_arch = "wasm32")]
use crate::conversation_api::{
    parse_message_list, parse_session, parse_session_list, session_messages_url,
    session_truncate_url, session_url, sessions_url,
};
#[cfg(target_arch = "wasm32")]
use crate::session_files::{
    complete_upload_url, create_session_json, create_upload_json, parse_session_files,
    parse_upload_response, reindex_document_url, session_file_url, session_files_url,
};

/// 浏览器 REST。空 `base_url` 表示同源 `/api/v1/chat/sessions*`。
/// native 不伪造成功；wasm32 走真实 Fetch。
pub struct BrowserRestClient {
    pub base_url: String,
    pub auth_token: Option<String>,
}

impl BrowserRestClient {
    pub fn new(base_url: &str, auth_token: Option<String>) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            auth_token,
        }
    }

    pub async fn get_profile(&self) -> Result<crate::auth::AuthUser, TransportError> {
        let body = self.get_bytes(&crate::auth::auth_me_url(&self.base_url)).await?;
        crate::auth::parse_auth_me_json(&body)
            .ok_or_else(|| TransportError::Framing("invalid profile response".into()))
    }

    pub async fn parse_turn_attachment(
        &self,
        filename: &str,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<contracts::chat::TurnAttachment, TransportError> {
        #[cfg(target_arch = "wasm32")]
        {
            let filename = crate::auth::encode_uri_component(filename);
            let mime_type = crate::auth::encode_uri_component(mime_type);
            let url = format!("{}/api/v1/chat/attachments/parse?filename={filename}&mime_type={mime_type}", self.base_url);
            let response = wasm_request::request_bytes(self, "POST", &url, Some(bytes), Some("application/octet-stream"), true).await?;
            serde_json::from_slice(&response).map_err(TransportError::from)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (filename, mime_type, bytes);
            self.unavailable()
        }
    }

    pub async fn update_profile(
        &self,
        profile: &crate::auth::AuthUser,
    ) -> Result<crate::auth::AuthUser, TransportError> {
        #[cfg(target_arch = "wasm32")]
        {
            let body = serde_json::to_vec(&serde_json::json!({
                "full_name": profile.full_name,
                "bio": profile.bio,
                "contact_url": profile.contact_url,
                "public_profile_enabled": profile.public_profile_enabled,
            }))?;
            let response = wasm_request::request_bytes(
                self, "PUT", &format!("{}/api/auth/profile", self.base_url),
                Some(&body), Some("application/json"), true,
            ).await?;
            crate::auth::parse_auth_me_json(&response)
                .ok_or_else(|| TransportError::Framing("invalid profile response".into()))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = profile;
            self.unavailable()
        }
    }

    pub async fn accept_workspace_invite(
        &self,
        workspace_id: &str,
        member_id: &str,
    ) -> Result<(), TransportError> {
        #[cfg(target_arch = "wasm32")]
        {
            let wid = crate::conversation_api::encode_path_segment(workspace_id);
            let mid = crate::conversation_api::encode_path_segment(member_id);
            wasm_request::request_bytes(
                self, "POST", &format!("{}/api/v1/workspaces/{wid}/members/{mid}/accept", self.base_url),
                None, None, true,
            ).await?;
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (workspace_id, member_id);
            self.unavailable()
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl BrowserRestClient {
    fn unavailable<T>(&self) -> Result<T, TransportError> {
        let _ = &self.auth_token;
        Err(TransportError::Unavailable(format!(
            "browser REST adapter only exists on wasm32 browser targets (base {})",
            self.base_url
        )))
    }

    /// 原始 GET 字节（与 wasm32 版对齐；native 一律 Unavailable）。
    pub async fn get_bytes(&self, _url: &str) -> Result<Vec<u8>, TransportError> {
        self.unavailable()
    }

    pub async fn list_sessions(&self) -> Result<ChatSessionListResponse, TransportError> {
        self.unavailable()
    }

    pub async fn transcribe_audio(
        &self,
        _audio_base64: &str,
        _format: &str,
        _language: Option<&str>,
    ) -> Result<String, TransportError> {
        self.unavailable()
    }

    pub async fn get_session(&self, _session_id: &str) -> Result<ChatSession, TransportError> {
        self.unavailable()
    }

    pub async fn list_messages(
        &self,
        _session_id: &str,
    ) -> Result<ChatMessageListResponse, TransportError> {
        self.unavailable()
    }

    pub async fn truncate_messages(
        &self,
        _session_id: &str,
        _from_message_id: i64,
    ) -> Result<contracts::chat::TruncateMessagesResponse, TransportError> {
        self.unavailable()
    }

    pub async fn create_personal_session(&self) -> Result<ChatSession, TransportError> {
        self.unavailable()
    }

    pub async fn list_session_files(
        &self,
        _session_id: &str,
    ) -> Result<SessionFilesResponse, TransportError> {
        self.unavailable()
    }

    pub async fn create_session_file_upload(
        &self,
        _session_id: &str,
        _filename: &str,
        _file_size: u64,
        _mime_type: &str,
    ) -> Result<CreateDocumentUploadResponse, TransportError> {
        self.unavailable()
    }

    pub async fn put_upload_bytes(
        &self,
        _upload_url: &str,
        _bytes: &[u8],
        _mime_type: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn complete_upload(&self, _document_id: &str) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn delete_session_file(
        &self,
        _session_id: &str,
        _binding_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn reindex_document(&self, _document_id: &str) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn submit_feedback(
        &self,
        _session_id: &str,
        _message_id: i64,
        _rating: contracts::chat::MessageFeedbackRating,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn submit_user_feedback(
        &self,
        _kind: &str,
        _message: &str,
        _page_url: Option<&str>,
        _locale: Option<&str>,
        _app_version: Option<&str>,
    ) -> Result<crate::feedback_api::FeedbackRow, TransportError> {
        self.unavailable()
    }

    pub async fn list_admin_feedback(
        &self,
    ) -> Result<crate::feedback_api::FeedbackListResponse, TransportError> {
        self.unavailable()
    }

    pub async fn list_workspaces(
        &self,
    ) -> Result<contracts::workspaces::WorkspaceListResponse, TransportError> {
        self.unavailable()
    }

    pub async fn create_workspace(
        &self,
        _name: &str,
        _description: &str,
    ) -> Result<contracts::workspaces::WorkspaceResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_workspace(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::workspaces::WorkspaceResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_document_content(&self, _document_id: &str) -> Result<contracts::documents::DocumentContentResponse, TransportError> {
        Err(TransportError::Unavailable("Browser-only request".into()))
    }

    pub async fn list_workspace_documents(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::documents::DocumentsResponse, TransportError> {
        self.unavailable()
    }

    pub async fn delete_document(
        &self,
        _document_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn rename_document(
        &self,
        _document_id: &str,
        _filename: &str,
    ) -> Result<contracts::documents::Document, TransportError> {
        self.unavailable()
    }

    pub async fn group_workspace_sources(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::workspaces::SourceGroupsResponse, TransportError> {
        self.unavailable()
    }

    pub async fn workspace_source_groups(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::workspaces::SourceGroupsResponse, TransportError> {
        self.unavailable()
    }

    pub async fn clear_workspace_source_groups(
        &self,
        _workspace_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn list_workspace_notes(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::workspaces::WorkspaceNoteListResponse, TransportError> {
        self.unavailable()
    }

    pub async fn create_workspace_note(
        &self,
        _workspace_id: &str,
        _title: &str,
        _content: &str,
    ) -> Result<contracts::workspaces::WorkspaceNoteResponse, TransportError> {
        self.unavailable()
    }

    pub async fn delete_workspace_note(
        &self,
        _workspace_id: &str,
        _note_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn create_share(
        &self,
        _workspace_id: &str,
        _expires_at: Option<&str>,
    ) -> Result<contracts::share::ShareTokenResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_share_settings(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::share::ShareSettings, TransportError> {
        self.unavailable()
    }

    pub async fn update_share_settings(
        &self,
        _workspace_id: &str,
        _access_level: &str,
        _allow_download: bool,
        _anon_question_limit: Option<i32>,
    ) -> Result<contracts::share::ShareSettings, TransportError> {
        self.unavailable()
    }

    pub async fn list_members(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::share::MembersResponse, TransportError> {
        self.unavailable()
    }

    pub async fn invite_member(
        &self,
        _workspace_id: &str,
        _email: &str,
        _role: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn remove_member(
        &self,
        _workspace_id: &str,
        _member_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn list_api_keys(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::ApiKeyListResponse, TransportError> {
        self.unavailable()
    }

    pub async fn create_api_key(
        &self,
        _workspace_id: &str,
        _req: &contracts::CreateApiKeyRequest,
    ) -> Result<contracts::CreateApiKeyResponse, TransportError> {
        self.unavailable()
    }

    pub async fn revoke_api_key(
        &self,
        _workspace_id: &str,
        _key_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn mint_agent_token(
        &self,
        _ttl_minutes: Option<u32>,
    ) -> Result<contracts::AgentTokenPayload, TransportError> {
        self.unavailable()
    }

    pub async fn get_share_analytics(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::share::ShareAnalyticsResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_share_access_logs(
        &self,
        _workspace_id: &str,
    ) -> Result<contracts::share::AccessLogsResponse, TransportError> {
        self.unavailable()
    }

    pub async fn revoke_share(
        &self,
        _workspace_id: &str,
        _token: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn get_shared_workspace(
        &self,
        _token: &str,
    ) -> Result<contracts::share::SharedWorkspacePayload, TransportError> {
        self.unavailable()
    }

    pub async fn get_public_user_shares(
        &self,
        _user_id: &str,
    ) -> Result<contracts::share::PublicUserShares, TransportError> {
        self.unavailable()
    }

    pub async fn get_share_quota(
        &self,
    ) -> Result<contracts::share::ShareQuotaSummary, TransportError> {
        self.unavailable()
    }

    pub async fn list_notifications(
        &self,
    ) -> Result<crate::notifications::NotificationsResponse, TransportError> {
        self.unavailable()
    }

    pub async fn mark_notification_read(
        &self,
        _notification_id: &str,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn mark_all_notifications_read(&self) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn get_billing_plans(
        &self,
    ) -> Result<crate::billing_api::BillingPlansResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_wallet_balance(
        &self,
    ) -> Result<crate::billing_api::WalletBalanceResponse, TransportError> {
        self.unavailable()
    }

    pub async fn list_topup_packs(
        &self,
    ) -> Result<Vec<crate::billing_api::TopupPack>, TransportError> {
        self.unavailable()
    }

    pub async fn create_checkout_session(
        &self,
        _req: &crate::billing_api::CheckoutRequest,
    ) -> Result<crate::billing_api::CheckoutResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_order_status(
        &self,
        _order_id: &str,
    ) -> Result<crate::billing_api::BillingOrderStatusResponse, TransportError> {
        self.unavailable()
    }

    pub async fn list_admin_accounts(
        &self,
        _page: usize,
        _per_page: usize,
    ) -> Result<Vec<crate::admin_api::AdminAccountInfo>, TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_account(
        &self,
        _owner_user_id: &str,
    ) -> Result<crate::admin_api::AdminAccountInfo, TransportError> {
        self.unavailable()
    }

    pub async fn list_admin_users(
        &self,
        _owner_user_id: &str,
    ) -> Result<Vec<crate::admin_api::AdminUserInfo>, TransportError> {
        self.unavailable()
    }

    pub async fn delete_admin_user(&self, _user_id: &str) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_usage(
        &self,
        _owner_user_id: &str,
        _period: &str,
    ) -> Result<crate::admin_api::AdminUsageStats, TransportError> {
        self.unavailable()
    }

    pub async fn block_admin_account(
        &self,
        _owner_user_id: &str,
        _blocked: bool,
    ) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_health(
        &self,
    ) -> Result<crate::admin_api::AdminHealthStatus, TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_billing_overview(
        &self,
    ) -> Result<crate::admin_api::AdminBillingOverview, TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_rag_health(
        &self,
    ) -> Result<crate::admin_api::AdminRagHealthStatus, TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_worker_status(
        &self,
    ) -> Result<crate::admin_api::AdminWorkerStatus, TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_degradation_status(
        &self,
    ) -> Result<crate::admin_api::AdminDegradationStatus, TransportError> {
        self.unavailable()
    }

    pub async fn list_admin_feature_flags(
        &self,
    ) -> Result<Vec<crate::admin_api::AdminFeatureFlagEntry>, TransportError> {
        self.unavailable()
    }

    pub async fn list_admin_feature_flag_change_requests(
        &self,
        _status: Option<&str>,
    ) -> Result<Vec<crate::admin_api::AdminFeatureFlagChangeRequest>, TransportError> {
        self.unavailable()
    }

    pub async fn create_admin_feature_flag_change_request(
        &self,
        _flag_key: &str,
        _enabled: bool,
        _reason: &str,
    ) -> Result<crate::admin_api::AdminFeatureFlagChangeRequest, TransportError> {
        self.unavailable()
    }

    pub async fn review_admin_feature_flag_change_request(
        &self,
        _request_id: &str,
        _approved: bool,
        _review_note: Option<&str>,
    ) -> Result<crate::admin_api::AdminFeatureFlagChangeRequest, TransportError> {
        self.unavailable()
    }

    pub async fn list_admin_audit_logs(
        &self,
        _query: &crate::admin_api::AdminAuditLogQuery,
    ) -> Result<crate::admin_api::AdminAuditLogPage, TransportError> {
        self.unavailable()
    }

    pub async fn get_admin_audit_logs_csv(
        &self,
        _query: &crate::admin_api::AdminAuditLogQuery,
    ) -> Result<Vec<u8>, TransportError> {
        self.unavailable()
    }

    pub async fn broadcast_admin_notification(
        &self,
        _req: &crate::admin_api::AdminBroadcastRequest,
    ) -> Result<crate::admin_api::AdminBroadcastResult, TransportError> {
        self.unavailable()
    }

    pub async fn get_usage_summary(
        &self,
        _days: u32,
    ) -> Result<crate::billing_api::UsageSummaryResponse, TransportError> {
        self.unavailable()
    }

    pub async fn get_preferences(&self) -> Result<crate::preferences::UserPreferences, TransportError> {
        self.unavailable()
    }

    pub async fn put_preferences(
        &self,
        _prefs: &crate::preferences::UserPreferences,
    ) -> Result<crate::preferences::UserPreferences, TransportError> {
        self.unavailable()
    }

    pub async fn update_workspace(
        &self,
        _workspace_id: &str,
        _name: &str,
        _description: &str,
    ) -> Result<contracts::workspaces::WorkspaceResponse, TransportError> {
        self.unavailable()
    }

    pub async fn delete_workspace(&self, _workspace_id: &str) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn update_session(
        &self,
        _session_id: &str,
        _title: Option<&str>,
        _pinned: Option<bool>,
    ) -> Result<contracts::workspaces::ChatSession, TransportError> {
        self.unavailable()
    }

    pub async fn delete_session(&self, _session_id: &str) -> Result<(), TransportError> {
        self.unavailable()
    }

    pub async fn create_workspace_document_upload(
        &self,
        _workspace_id: &str,
        _filename: &str,
        _file_size: u64,
        _mime_type: &str,
    ) -> Result<CreateDocumentUploadResponse, TransportError> {
        self.unavailable()
    }

    pub async fn add_workspace_source_url(
        &self,
        _workspace_id: &str,
        _url: &str,
    ) -> Result<CreateDocumentUploadResponse, TransportError> {
        self.unavailable()
    }

    pub async fn update_workspace_note(
        &self,
        _workspace_id: &str,
        _note_id: &str,
        _title: &str,
        _content: &str,
    ) -> Result<contracts::workspaces::WorkspaceNoteResponse, TransportError> {
        self.unavailable()
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_request {
    use super::BrowserRestClient;
    use crate::transport::{TransportError, extract_error_message};
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{AbortController, Headers, Request, RequestInit, RequestMode, Response};

    /// 普通 REST 请求的兜底超时：无时限的 fetch 会把 loading/busy 态永久挂起。
    const REST_TIMEOUT_MS: i32 = 30_000;

    pub async fn get_bytes(
        client: &BrowserRestClient,
        url: &str,
    ) -> Result<Vec<u8>, TransportError> {
        request_bytes(client, "GET", url, None, None, true).await
    }

    pub async fn request_bytes(
        client: &BrowserRestClient,
        method: &str,
        url: &str,
        body: Option<&[u8]>,
        content_type: Option<&str>,
        send_auth: bool,
    ) -> Result<Vec<u8>, TransportError> {
        let headers = Headers::new().map_err(network_error)?;
        headers
            .set("Accept", "application/json")
            .map_err(network_error)?;
        if let Some(content_type) = content_type {
            headers
                .set("Content-Type", content_type)
                .map_err(network_error)?;
        }
        if send_auth {
            if let Some(token) = client.auth_token.as_deref().filter(|token| !token.is_empty()) {
                headers
                    .set("Authorization", &format!("Bearer {token}"))
                    .map_err(network_error)?;
            }
        }

        let init = RequestInit::new();
        init.set_method(method);
        init.set_mode(RequestMode::Cors);
        init.set_headers_headers(&headers);
        let json_text;
        if let Some(bytes) = body {
            if content_type == Some("application/json") {
                json_text = String::from_utf8_lossy(bytes).into_owned();
                init.set_body_opt_str(Some(json_text.as_str()));
            } else {
                let parts = js_sys::Array::new();
                parts.push(&js_sys::Uint8Array::from(bytes));
                let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)
                    .map_err(network_error)?;
                init.set_body(blob.as_ref());
            }
        }

        let window = web_sys::window()
            .ok_or_else(|| TransportError::Unavailable("no window object".to_string()))?;
        let controller = AbortController::new().map_err(network_error)?;
        let signal = controller.signal();
        let timeout = wasm_bindgen::closure::Closure::once(move || controller.abort());
        let timeout_id = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                timeout.as_ref().unchecked_ref(),
                REST_TIMEOUT_MS,
            )
            .map_err(network_error)?;
        init.set_signal(Some(&signal));

        let request = Request::new_with_str_and_init(url, &init).map_err(network_error)?;
        let fetch_result = JsFuture::from(window.fetch_with_request(&request)).await;
        window.clear_timeout_with_handle(timeout_id);
        drop(timeout);
        let response: Response = fetch_result
            .map_err(network_error)?
            .dyn_into()
            .map_err(network_error)?;

        let status = response.status();
        if status == 204 || status == 205 {
            return Ok(Vec::new());
        }
        let body_text = read_text(&response).await?;
        if !(200..=299).contains(&status) {
            return Err(TransportError::from_http_status(
                status,
                extract_error_message(&body_text),
            ));
        }
        if body_text.is_empty() {
            if method == "GET" {
                return Err(TransportError::EmptyBody);
            }
            return Ok(Vec::new());
        }
        Ok(body_text.into_bytes())
    }

    async fn read_text(response: &Response) -> Result<String, TransportError> {
        let promise = response.text().map_err(network_error)?;
        let text = JsFuture::from(promise)
            .await
            .map_err(network_error)?;
        text.as_string().ok_or_else(|| TransportError::Framing("response body was not text".into()))
    }

    fn network_error(value: wasm_bindgen::JsValue) -> TransportError {
        let message = value
            .as_string()
            .or_else(|| {
                js_sys::Reflect::get(&value, &wasm_bindgen::JsValue::from_str("message"))
                    .ok()
                    .and_then(|inner| inner.as_string())
            })
            .unwrap_or_else(|| format!("{value:?}"));
        TransportError::Network(message)
    }
}

#[cfg(target_arch = "wasm32")]
impl BrowserRestClient {
    /// 原始 GET 字节（与 native stub 同名对齐；供非 /api/v1 的公开静态资源使用）。
    pub async fn get_bytes(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        wasm_request::get_bytes(self, url).await
    }

    pub async fn list_sessions(&self) -> Result<ChatSessionListResponse, TransportError> {
        parse_session_list(&wasm_request::get_bytes(self, &sessions_url(&self.base_url)).await?)
    }

    pub async fn get_session(&self, session_id: &str) -> Result<ChatSession, TransportError> {
        parse_session(
            &wasm_request::get_bytes(self, &session_url(&self.base_url, session_id)).await?,
        )
    }

    pub async fn list_messages(
        &self,
        session_id: &str,
    ) -> Result<ChatMessageListResponse, TransportError> {
        parse_message_list(
            &wasm_request::get_bytes(self, &session_messages_url(&self.base_url, session_id))
                .await?,
        )
    }

    /// 编辑并重发：截掉 from_message_id 起（含）之后的服务端历史。
    pub async fn truncate_messages(
        &self,
        session_id: &str,
        from_message_id: i64,
    ) -> Result<contracts::chat::TruncateMessagesResponse, TransportError> {
        let body = serde_json::to_vec(&contracts::chat::TruncateMessagesRequest {
            from_message_id,
        })
        .map_err(TransportError::from)?;
        let bytes = wasm_request::request_bytes(
            self,
            "POST",
            &session_truncate_url(&self.base_url, session_id),
            Some(&body),
            Some("application/json"),
            true,
        )
        .await?;
        serde_json::from_slice(&bytes).map_err(TransportError::from)
    }

    pub async fn create_personal_session(&self) -> Result<ChatSession, TransportError> {
        parse_session(
            &wasm_request::request_bytes(
                self,
                "POST",
                &sessions_url(&self.base_url),
                Some(&create_session_json()),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn list_session_files(
        &self,
        session_id: &str,
    ) -> Result<SessionFilesResponse, TransportError> {
        parse_session_files(
            &wasm_request::get_bytes(self, &session_files_url(&self.base_url, session_id)).await?,
        )
    }

    pub async fn create_session_file_upload(
        &self,
        session_id: &str,
        filename: &str,
        file_size: u64,
        mime_type: &str,
    ) -> Result<CreateDocumentUploadResponse, TransportError> {
        let body = create_upload_json(filename, file_size, mime_type)?;
        parse_upload_response(
            &wasm_request::request_bytes(
                self,
                "POST",
                &session_files_url(&self.base_url, session_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    /// Platform voice input: base64 clip → POST /api/v1/asr → transcript.
    pub async fn transcribe_audio(
        &self,
        audio_base64: &str,
        format: &str,
        language: Option<&str>,
    ) -> Result<String, TransportError> {
        let body = serde_json::to_vec(&contracts::chat::AsrRequest {
            audio_base64: audio_base64.to_string(),
            format: Some(format.to_string()),
            language: language.map(|v| v.to_string()),
        })
        .map_err(|e| TransportError::Framing(e.to_string()))?;
        let bytes = wasm_request::request_bytes(
            self,
            "POST",
            &format!("{}/api/v1/asr", self.base_url),
            Some(&body),
            Some("application/json"),
            true,
        )
        .await?;
        let response: contracts::chat::AsrResponse =
            serde_json::from_slice(&bytes).map_err(|e| TransportError::Framing(e.to_string()))?;
        Ok(response.text)
    }

    pub async fn put_upload_bytes(
        &self,
        upload_url: &str,
        bytes: &[u8],
        mime_type: &str,
    ) -> Result<(), TransportError> {
        let resolved = crate::session_files::resolve_upload_url(&self.base_url, upload_url);
        wasm_request::request_bytes(
            self,
            "PUT",
            &resolved,
            Some(bytes),
            Some(mime_type),
            false,
        )
        .await?;
        Ok(())
    }

    pub async fn complete_upload(&self, document_id: &str) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "POST",
            &complete_upload_url(&self.base_url, document_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn delete_session_file(
        &self,
        session_id: &str,
        binding_id: &str,
    ) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &session_file_url(&self.base_url, session_id, binding_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn reindex_document(&self, document_id: &str) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "POST",
            &reindex_document_url(&self.base_url, document_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn submit_feedback(
        &self,
        session_id: &str,
        message_id: i64,
        rating: contracts::chat::MessageFeedbackRating,
    ) -> Result<(), TransportError> {
        let body = serde_json::to_vec(&contracts::chat::MessageFeedbackRequest {
            session_id: session_id.to_string(),
            message_id,
            rating,
        })?;
        wasm_request::request_bytes(
            self,
            "POST",
            &crate::conversation_api::message_feedback_url(&self.base_url, session_id, message_id),
            Some(&body),
            Some("application/json"),
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn list_workspaces(
        &self,
    ) -> Result<contracts::workspaces::WorkspaceListResponse, TransportError> {
        crate::workspace_api::parse_workspace_list(
            &wasm_request::get_bytes(self, &crate::workspace_api::workspaces_url(&self.base_url))
                .await?,
        )
    }

    pub async fn create_workspace(
        &self,
        name: &str,
        description: &str,
    ) -> Result<contracts::workspaces::WorkspaceResponse, TransportError> {
        let body = crate::workspace_api::create_workspace_json(name, description)?;
        crate::workspace_api::parse_workspace_response(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::workspace_api::workspaces_url(&self.base_url),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn get_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::workspaces::WorkspaceResponse, TransportError> {
        crate::workspace_api::parse_workspace_response(
            &wasm_request::get_bytes(
                self,
                &crate::workspace_api::workspace_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn get_document_content(&self, document_id: &str) -> Result<contracts::documents::DocumentContentResponse, TransportError> {
        let url = format!("{}/api/v1/documents/{}/content", self.base_url.trim_end_matches('/'), crate::conversation_api::encode_path_segment(document_id));
        Ok(serde_json::from_slice(&wasm_request::get_bytes(self, &url).await?)?)
    }

    pub async fn list_workspace_documents(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::documents::DocumentsResponse, TransportError> {
        crate::workspace_api::parse_workspace_documents(
            &wasm_request::get_bytes(
                self,
                &crate::workspace_api::workspace_documents_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn delete_document(
        &self,
        document_id: &str,
    ) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &crate::workspace_api::document_url(
                &self.base_url,
                document_id,
            ),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn rename_document(
        &self,
        document_id: &str,
        filename: &str,
    ) -> Result<contracts::documents::Document, TransportError> {
        let body = serde_json::to_vec(&serde_json::json!({"filename": filename}))?;
        serde_json::from_slice(
            &wasm_request::request_bytes(
                self,
                "PUT",
                &crate::workspace_api::document_url(&self.base_url, document_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
        .map_err(TransportError::from)
    }

    pub async fn group_workspace_sources(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::workspaces::SourceGroupsResponse, TransportError> {
        serde_json::from_slice(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::workspace_api::workspace_source_groups_url(&self.base_url, workspace_id),
                None,
                None,
                true,
            )
            .await?,
        )
        .map_err(TransportError::from)
    }

    pub async fn workspace_source_groups(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::workspaces::SourceGroupsResponse, TransportError> {
        serde_json::from_slice(
            &wasm_request::get_bytes(
                self,
                &crate::workspace_api::workspace_source_groups_url(&self.base_url, workspace_id),
            )
            .await?,
        )
        .map_err(TransportError::from)
    }

    pub async fn clear_workspace_source_groups(
        &self,
        workspace_id: &str,
    ) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &crate::workspace_api::workspace_source_groups_url(&self.base_url, workspace_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn list_workspace_notes(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::workspaces::WorkspaceNoteListResponse, TransportError> {
        crate::workspace_api::parse_workspace_notes(
            &wasm_request::get_bytes(
                self,
                &crate::workspace_api::workspace_notes_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn create_workspace_note(
        &self,
        workspace_id: &str,
        title: &str,
        content: &str,
    ) -> Result<contracts::workspaces::WorkspaceNoteResponse, TransportError> {
        let body = crate::workspace_api::create_note_json(title, content)?;
        let bytes = wasm_request::request_bytes(
            self,
            "POST",
            &crate::workspace_api::workspace_notes_url(&self.base_url, workspace_id),
            Some(&body),
            Some("application/json"),
            true,
        )
        .await?;
        serde_json::from_slice(&bytes).map_err(TransportError::from)
    }

    pub async fn delete_workspace_note(
        &self,
        workspace_id: &str,
        note_id: &str,
    ) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &crate::workspace_api::workspace_note_url(&self.base_url, workspace_id, note_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn create_share(
        &self,
        workspace_id: &str,
        expires_at: Option<&str>,
    ) -> Result<contracts::share::ShareTokenResponse, TransportError> {
        let body = match expires_at {
            Some(at) => serde_json::json!({"role": "viewer", "expires_at": at}).to_string(),
            None => r#"{"role":"viewer"}"#.to_string(),
        };
        crate::share_api::parse_share_token(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::share_api::share_url(&self.base_url, workspace_id),
                Some(body.as_bytes()),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    /// D-FB: submit feedback to the platform inbox (distinct from
    /// message-level `submit_feedback` ratings).
    pub async fn submit_user_feedback(
        &self,
        kind: &str,
        message: &str,
        page_url: Option<&str>,
        locale: Option<&str>,
        app_version: Option<&str>,
    ) -> Result<crate::feedback_api::FeedbackRow, TransportError> {
        let body = serde_json::to_vec(&crate::feedback_api::SubmitUserFeedbackRequest {
            kind,
            message,
            page_url,
            locale,
            app_version,
        })?;
        crate::feedback_api::parse_feedback_row(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::feedback_api::feedback_url(&self.base_url),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn list_admin_feedback(
        &self,
    ) -> Result<crate::feedback_api::FeedbackListResponse, TransportError> {
        crate::feedback_api::parse_feedback_list(
            &wasm_request::get_bytes(
                self,
                &crate::feedback_api::admin_feedback_url(&self.base_url),
            )
            .await?,
        )
    }

    pub async fn get_share_settings(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::share::ShareSettings, TransportError> {
        crate::share_api::parse_share_settings(
            &wasm_request::get_bytes(
                self,
                &crate::share_api::share_settings_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn update_share_settings(
        &self,
        workspace_id: &str,
        access_level: &str,
        allow_download: bool,
        anon_question_limit: Option<i32>,
    ) -> Result<contracts::share::ShareSettings, TransportError> {
        let mut body = serde_json::json!({
            "access_level": access_level,
            "allow_download": allow_download,
        });
        if let Some(limit) = anon_question_limit {
            body["anon_question_limit"] = serde_json::json!(limit);
        }
        let body = body.to_string();
        crate::share_api::parse_share_settings(
            &wasm_request::request_bytes(
                self,
                "PUT",
                &crate::share_api::share_settings_url(&self.base_url, workspace_id),
                Some(body.as_bytes()),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn list_members(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::share::MembersResponse, TransportError> {
        crate::share_api::parse_members(
            &wasm_request::get_bytes(
                self,
                &crate::share_api::members_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn invite_member(
        &self,
        workspace_id: &str,
        email: &str,
        role: &str,
    ) -> Result<(), TransportError> {
        let body = serde_json::json!({"email": email, "role": role}).to_string();
        wasm_request::request_bytes(
            self,
            "POST",
            &format!(
                "{}/invite",
                crate::share_api::members_url(&self.base_url, workspace_id)
            ),
            Some(body.as_bytes()),
            Some("application/json"),
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn remove_member(
        &self,
        workspace_id: &str,
        member_id: &str,
    ) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &format!(
                "{}/{}",
                crate::share_api::members_url(&self.base_url, workspace_id),
                crate::conversation_api::encode_path_segment(member_id)
            ),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn list_api_keys(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::ApiKeyListResponse, TransportError> {
        crate::share_api::parse_api_key_list(
            &wasm_request::get_bytes(
                self,
                &crate::share_api::api_keys_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn create_api_key(
        &self,
        workspace_id: &str,
        req: &contracts::CreateApiKeyRequest,
    ) -> Result<contracts::CreateApiKeyResponse, TransportError> {
        let body = serde_json::to_vec(req).map_err(TransportError::from)?;
        crate::share_api::parse_created_api_key(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::share_api::api_keys_url(&self.base_url, workspace_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn revoke_api_key(
        &self,
        workspace_id: &str,
        key_id: &str,
    ) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &crate::share_api::api_key_url(&self.base_url, workspace_id, key_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn mint_agent_token(
        &self,
        ttl_minutes: Option<u32>,
    ) -> Result<contracts::AgentTokenPayload, TransportError> {
        let body = serde_json::to_vec(&contracts::AgentTokenRequest { ttl_minutes })
            .map_err(TransportError::from)?;
        crate::share_api::parse_agent_token(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::share_api::agent_token_url(&self.base_url),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn get_share_analytics(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::share::ShareAnalyticsResponse, TransportError> {
        crate::share_api::parse_share_analytics(
            &wasm_request::get_bytes(
                self,
                &crate::share_api::share_analytics_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn get_share_access_logs(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::share::AccessLogsResponse, TransportError> {
        crate::share_api::parse_access_logs(
            &wasm_request::get_bytes(
                self,
                &crate::share_api::share_access_logs_url(&self.base_url, workspace_id),
            )
            .await?,
        )
    }

    pub async fn revoke_share(
        &self,
        workspace_id: &str,
        token: &str,
    ) -> Result<(), TransportError> {
        let trimmed = crate::conversation_api::trim_base_url(&self.base_url);
        let url = format!(
            "{trimmed}/api/v1/workspaces/{}/share/{}",
            crate::conversation_api::encode_path_segment(workspace_id),
            crate::conversation_api::encode_path_segment(token)
        );
        wasm_request::request_bytes(self, "DELETE", &url, None, None, true).await?;
        Ok(())
    }

    pub async fn get_shared_workspace(
        &self,
        token: &str,
    ) -> Result<contracts::share::SharedWorkspacePayload, TransportError> {
        crate::share_api::parse_shared_workspace(
            &wasm_request::get_bytes(self, &crate::share_api::shared_kb_url(&self.base_url, token))
                .await?,
        )
    }

    pub async fn get_share_quota(
        &self,
    ) -> Result<contracts::share::ShareQuotaSummary, TransportError> {
        crate::share_api::parse_share_quota(
            &wasm_request::get_bytes(self, &crate::share_api::share_quota_url(&self.base_url))
                .await?,
        )
    }

    pub async fn get_public_user_shares(
        &self,
        user_id: &str,
    ) -> Result<contracts::share::PublicUserShares, TransportError> {
        crate::share_api::parse_public_user_shares(
            &wasm_request::get_bytes(
                self,
                &crate::share_api::public_user_shares_url(&self.base_url, user_id),
            )
            .await?,
        )
    }

    pub async fn list_notifications(
        &self,
    ) -> Result<crate::notifications::NotificationsResponse, TransportError> {
        crate::notifications::parse_notifications(
            &wasm_request::get_bytes(self, &crate::notifications::notifications_url(&self.base_url))
                .await?,
        )
    }

    pub async fn mark_notification_read(
        &self,
        notification_id: &str,
    ) -> Result<(), TransportError> {
        let body = b"{}";
        wasm_request::request_bytes(
            self,
            "POST",
            &crate::notifications::notification_read_url(&self.base_url, notification_id),
            Some(body),
            Some("application/json"),
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn mark_all_notifications_read(&self) -> Result<(), TransportError> {
        let body = b"{}";
        wasm_request::request_bytes(
            self,
            "POST",
            &crate::notifications::notifications_read_all_url(&self.base_url),
            Some(body),
            Some("application/json"),
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn get_billing_plans(
        &self,
    ) -> Result<crate::billing_api::BillingPlansResponse, TransportError> {
        crate::billing_api::parse_billing_plans(
            &wasm_request::get_bytes(self, &crate::billing_api::billing_plans_url(&self.base_url))
                .await?,
        )
    }

    pub async fn get_wallet_balance(
        &self,
    ) -> Result<crate::billing_api::WalletBalanceResponse, TransportError> {
        crate::billing_api::parse_wallet_balance(
            &wasm_request::get_bytes(self, &crate::billing_api::wallet_balance_url(&self.base_url))
                .await?,
        )
    }

    pub async fn list_topup_packs(
        &self,
    ) -> Result<Vec<crate::billing_api::TopupPack>, TransportError> {
        crate::billing_api::parse_topup_packs(
            &wasm_request::get_bytes(self, &crate::billing_api::topup_packs_url(&self.base_url))
                .await?,
        )
    }

    pub async fn create_checkout_session(
        &self,
        req: &crate::billing_api::CheckoutRequest,
    ) -> Result<crate::billing_api::CheckoutResponse, TransportError> {
        let body = serde_json::to_vec(req)?;
        crate::billing_api::parse_checkout_response(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::billing_api::checkout_session_url(&self.base_url),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn get_order_status(
        &self,
        order_id: &str,
    ) -> Result<crate::billing_api::BillingOrderStatusResponse, TransportError> {
        crate::billing_api::parse_order_status(
            &wasm_request::get_bytes(
                self,
                &crate::billing_api::order_status_url(&self.base_url, order_id),
            )
            .await?,
        )
    }

    pub async fn list_admin_accounts(
        &self,
        page: usize,
        per_page: usize,
    ) -> Result<Vec<crate::admin_api::AdminAccountInfo>, TransportError> {
        crate::admin_api::parse_admin_accounts(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_accounts_url(&self.base_url, page, per_page),
            )
            .await?,
        )
    }

    pub async fn get_admin_account(
        &self,
        owner_user_id: &str,
    ) -> Result<crate::admin_api::AdminAccountInfo, TransportError> {
        crate::admin_api::parse_admin_account(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_account_url(&self.base_url, owner_user_id),
            )
            .await?,
        )
    }

    pub async fn list_admin_users(
        &self,
        owner_user_id: &str,
    ) -> Result<Vec<crate::admin_api::AdminUserInfo>, TransportError> {
        crate::admin_api::parse_admin_users(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_users_url(&self.base_url, owner_user_id),
            )
            .await?,
        )
    }

    pub async fn delete_admin_user(&self, user_id: &str) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &crate::admin_api::admin_user_url(&self.base_url, user_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn get_admin_usage(
        &self,
        owner_user_id: &str,
        period: &str,
    ) -> Result<crate::admin_api::AdminUsageStats, TransportError> {
        crate::admin_api::parse_admin_usage(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_usage_url(&self.base_url, owner_user_id, period),
            )
            .await?,
        )
    }

    pub async fn block_admin_account(
        &self,
        owner_user_id: &str,
        blocked: bool,
    ) -> Result<(), TransportError> {
        let payload = serde_json::json!({
            "owner_user_id": owner_user_id,
            "blocked": blocked,
        });
        let body = serde_json::to_vec(&payload)?;
        wasm_request::request_bytes(
            self,
            "POST",
            &crate::admin_api::admin_billing_block_url(&self.base_url),
            Some(&body),
            Some("application/json"),
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn get_admin_health(
        &self,
    ) -> Result<crate::admin_api::AdminHealthStatus, TransportError> {
        crate::admin_api::parse_admin_health(
            &wasm_request::get_bytes(self, &crate::admin_api::admin_health_url(&self.base_url))
                .await?,
        )
    }

    pub async fn get_admin_billing_overview(
        &self,
    ) -> Result<crate::admin_api::AdminBillingOverview, TransportError> {
        crate::admin_api::parse_admin_billing(
            &wasm_request::get_bytes(self, &crate::admin_api::admin_billing_url(&self.base_url))
                .await?,
        )
    }

    pub async fn get_admin_rag_health(
        &self,
    ) -> Result<crate::admin_api::AdminRagHealthStatus, TransportError> {
        crate::admin_api::parse_admin_rag_health(
            &wasm_request::get_bytes(self, &crate::admin_api::admin_rag_health_url(&self.base_url))
                .await?,
        )
    }

    pub async fn get_admin_worker_status(
        &self,
    ) -> Result<crate::admin_api::AdminWorkerStatus, TransportError> {
        crate::admin_api::parse_admin_workers(
            &wasm_request::get_bytes(self, &crate::admin_api::admin_workers_url(&self.base_url))
                .await?,
        )
    }

    pub async fn get_admin_degradation_status(
        &self,
    ) -> Result<crate::admin_api::AdminDegradationStatus, TransportError> {
        crate::admin_api::parse_admin_degradation(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_degradation_url(&self.base_url),
            )
            .await?,
        )
    }

    pub async fn list_admin_feature_flags(
        &self,
    ) -> Result<Vec<crate::admin_api::AdminFeatureFlagEntry>, TransportError> {
        crate::admin_api::parse_admin_feature_flags(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_feature_flags_url(&self.base_url),
            )
            .await?,
        )
    }

    pub async fn list_admin_feature_flag_change_requests(
        &self,
        status: Option<&str>,
    ) -> Result<Vec<crate::admin_api::AdminFeatureFlagChangeRequest>, TransportError> {
        crate::admin_api::parse_admin_feature_flag_change_requests(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_feature_flag_change_requests_url(
                    &self.base_url,
                    status,
                ),
            )
            .await?,
        )
    }

    pub async fn create_admin_feature_flag_change_request(
        &self,
        flag_key: &str,
        enabled: bool,
        reason: &str,
    ) -> Result<crate::admin_api::AdminFeatureFlagChangeRequest, TransportError> {
        let payload = serde_json::json!({
            "enabled": enabled,
            "reason": reason,
        });
        let body = serde_json::to_vec(&payload)?;
        crate::admin_api::parse_admin_feature_flag_change_request(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::admin_api::admin_feature_flag_change_request_create_url(
                    &self.base_url,
                    flag_key,
                ),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn review_admin_feature_flag_change_request(
        &self,
        request_id: &str,
        approved: bool,
        review_note: Option<&str>,
    ) -> Result<crate::admin_api::AdminFeatureFlagChangeRequest, TransportError> {
        let payload = serde_json::json!({
            "approved": approved,
            "review_note": review_note,
        });
        let body = serde_json::to_vec(&payload)?;
        crate::admin_api::parse_admin_feature_flag_change_request(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::admin_api::admin_feature_flag_change_request_review_url(
                    &self.base_url,
                    request_id,
                ),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn list_admin_audit_logs(
        &self,
        query: &crate::admin_api::AdminAuditLogQuery,
    ) -> Result<crate::admin_api::AdminAuditLogPage, TransportError> {
        crate::admin_api::parse_admin_audit_logs(
            &wasm_request::get_bytes(
                self,
                &crate::admin_api::admin_audit_logs_url(&self.base_url, query),
            )
            .await?,
        )
    }

    pub async fn get_admin_audit_logs_csv(
        &self,
        query: &crate::admin_api::AdminAuditLogQuery,
    ) -> Result<Vec<u8>, TransportError> {
        let mut export_query = query.clone();
        export_query.page = None;
        export_query.per_page = None;
        let list_url =
            crate::admin_api::admin_audit_logs_url(&self.base_url, &export_query);
        let url = if list_url.contains('?') {
            format!("{list_url}&format=csv")
        } else {
            format!("{list_url}?format=csv")
        };
        wasm_request::get_bytes(self, &url).await
    }

    pub async fn broadcast_admin_notification(
        &self,
        req: &crate::admin_api::AdminBroadcastRequest,
    ) -> Result<crate::admin_api::AdminBroadcastResult, TransportError> {
        let body = serde_json::to_vec(req)?;
        crate::admin_api::parse_admin_broadcast(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::admin_api::admin_broadcast_url(&self.base_url),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn get_usage_summary(
        &self,
        days: u32,
    ) -> Result<crate::billing_api::UsageSummaryResponse, TransportError> {
        crate::billing_api::parse_usage_summary(
            &wasm_request::get_bytes(
                self,
                &crate::billing_api::usage_summary_url(&self.base_url, days),
            )
            .await?,
        )
    }

    pub async fn get_preferences(&self) -> Result<crate::preferences::UserPreferences, TransportError> {
        crate::preferences::parse_preferences(
            &wasm_request::get_bytes(self, &crate::preferences::preferences_url(&self.base_url))
                .await?,
        )
    }

    pub async fn put_preferences(
        &self,
        prefs: &crate::preferences::UserPreferences,
    ) -> Result<crate::preferences::UserPreferences, TransportError> {
        let body = serde_json::to_vec(prefs)?;
        crate::preferences::parse_preferences(
            &wasm_request::request_bytes(
                self,
                "PUT",
                &crate::preferences::preferences_url(&self.base_url),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn update_workspace(
        &self,
        workspace_id: &str,
        name: &str,
        description: &str,
    ) -> Result<contracts::workspaces::WorkspaceResponse, TransportError> {
        let body = crate::workspace_api::update_workspace_json(name, description)?;
        crate::workspace_api::parse_workspace_response(
            &wasm_request::request_bytes(
                self,
                "PATCH",
                &crate::workspace_api::workspace_url(&self.base_url, workspace_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn delete_workspace(&self, workspace_id: &str) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &crate::workspace_api::workspace_url(&self.base_url, workspace_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn update_session(
        &self,
        session_id: &str,
        title: Option<&str>,
        pinned: Option<bool>,
    ) -> Result<ChatSession, TransportError> {
        let body = crate::workspace_api::update_session_json(title, pinned)?;
        parse_session(
            &wasm_request::request_bytes(
                self,
                "PATCH",
                &session_url(&self.base_url, session_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn delete_session(&self, session_id: &str) -> Result<(), TransportError> {
        wasm_request::request_bytes(
            self,
            "DELETE",
            &session_url(&self.base_url, session_id),
            None,
            None,
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn create_workspace_document_upload(
        &self,
        workspace_id: &str,
        filename: &str,
        file_size: u64,
        mime_type: &str,
    ) -> Result<CreateDocumentUploadResponse, TransportError> {
        let body = create_upload_json(filename, file_size, mime_type)?;
        parse_upload_response(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::workspace_api::workspace_document_upload_url(&self.base_url, workspace_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn add_workspace_source_url(
        &self,
        workspace_id: &str,
        url: &str,
    ) -> Result<CreateDocumentUploadResponse, TransportError> {
        let body = serde_json::to_vec(&serde_json::json!({ "url": url }))?;
        parse_upload_response(
            &wasm_request::request_bytes(
                self,
                "POST",
                &crate::workspace_api::workspace_sources_url_endpoint(&self.base_url, workspace_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
    }

    pub async fn update_workspace_note(
        &self,
        workspace_id: &str,
        note_id: &str,
        title: &str,
        content: &str,
    ) -> Result<contracts::workspaces::WorkspaceNoteResponse, TransportError> {
        let body = crate::workspace_api::update_note_json(title, content)?;
        serde_json::from_slice(
            &wasm_request::request_bytes(
                self,
                "PUT",
                &crate::workspace_api::workspace_note_url(&self.base_url, workspace_id, note_id),
                Some(&body),
                Some("application/json"),
                true,
            )
            .await?,
        )
        .map_err(TransportError::from)
    }
}
