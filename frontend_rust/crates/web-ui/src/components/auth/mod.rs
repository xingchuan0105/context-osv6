pub mod email_field;
pub mod login_page;
pub mod password_field;
pub mod register_page;
pub mod reset_password_page;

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
