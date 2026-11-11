pub mod auth_shell;
pub mod email_field;
pub mod login_page;
pub mod password_field;
pub mod register_page;
pub mod reset_password_page;

pub use auth_shell::AuthShell;
pub use email_field::AuthEmailField;
pub use login_page::LoginPage;
pub use password_field::AuthPasswordField;
pub use register_page::RegisterPage;
pub use reset_password_page::{
    ResetPasswordConfirmPage, ResetPasswordRequestPage, ResetPasswordVerifyPage,
};

/// 邮箱失焦校验的宽松格式判据：非空、含 @、@ 两侧非空、含域内点号。
pub(crate) fn email_looks_valid(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else { return false; };
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// `?next=` 只接受站内绝对路径：拒绝 `https://…`、`//host` 与反斜杠变体。
/// 登录页与注册页共用同一判据，杜绝开放重定向。
pub(crate) fn safe_next_path(raw: Option<String>) -> Option<String> {
    raw.filter(|path| path.starts_with('/') && !path.starts_with("//") && !path.contains('\\'))
}

/// 把安全 `next` 编码成 query 片段（含前导 `?`）；None 时为空串。
/// 登录页 ↔ 注册页互链共用，保证两边跳转口径一致。
pub(crate) fn next_query(next: Option<&str>) -> String {
    match next {
        Some(path) => format!("?next={}", encode_query_value(path)),
        None => String::new(),
    }
}

/// 只需转义会破坏 query 的字符；`next` 已限定为站内路径。
fn encode_query_value(value: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::encode_uri_component(value).as_string().unwrap_or_else(|| value.to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        value
            .chars()
            .map(|c| match c {
                '/' | '?' | '&' | '=' | '#' | '%' => format!("%{:02X}", c as u8),
                other => other.to_string(),
            })
            .collect()
    }
}
