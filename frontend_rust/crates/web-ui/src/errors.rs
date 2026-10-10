use crate::i18n::{t_now, tf_now};
use web_sdk::TransportError;

/// 把传输错误翻译成用户可诊断的文案：
/// 端点返回 HTML（api_base 未配置/指向页面服务）与网络层失败单独表述，
/// 其余沿用底层描述。
pub fn describe_transport(err: &TransportError) -> String {
    match err {
        TransportError::HttpStatus { status, body } if body == "non-JSON error response" => {
            tf_now("errors.endpointMismatch", &[("status", &status.to_string())])
        }
        TransportError::Network(_) => t_now("errors.networkFailed"),
        TransportError::Server(_) => err.to_string(),
        _ => err.to_string(),
    }
}
