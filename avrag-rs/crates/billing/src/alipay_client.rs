use crate::types::BillingConfig;
use anyhow::{anyhow, bail, Result};
use base64::Engine;
use rsa::pkcs1v15::{SigningKey, VerifyingKey};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{
    pkcs1::DecodeRsaPrivateKey,
    pkcs8::{DecodePrivateKey, DecodePublicKey},
    RsaPrivateKey, RsaPublicKey,
};
use sha2::Sha256;

fn normalize_key_input(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '/' || *c == '=')
        .collect();
    cleaned
}

fn amount_from_fen(fen: i64) -> String {
    let sign = if fen < 0 { "-" } else { "" };
    let value = fen.abs();
    format!("{sign}{}.{:02}", value / 100, value % 100)
}

fn wrap_base64_64(b64: &str) -> String {
    b64.as_bytes()
        .chunks(64)
        .map(|chunk| std::str::from_utf8(chunk).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn load_private_key(raw: &str) -> Result<RsaPrivateKey> {
    let trimmed = raw.trim();
    if trimmed.contains("BEGIN RSA PRIVATE KEY") {
        return RsaPrivateKey::from_pkcs1_pem(trimmed)
            .map_err(|e| anyhow!("invalid alipay PKCS#1 private key: {}", e));
    }
    if trimmed.contains("BEGIN PRIVATE KEY") {
        return RsaPrivateKey::from_pkcs8_pem(trimmed)
            .map_err(|e| anyhow!("invalid alipay PKCS#8 private key: {}", e));
    }
    // Pure base64: try PKCS#8 first, then PKCS#1
    let cleaned = normalize_key_input(trimmed);
    let wrapped = wrap_base64_64(&cleaned);
    let pkcs8_pem = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----",
        wrapped
    );
    if let Ok(key) = RsaPrivateKey::from_pkcs8_pem(&pkcs8_pem) {
        return Ok(key);
    }
    let pkcs1_pem = format!(
        "-----BEGIN RSA PRIVATE KEY-----\n{}\n-----END RSA PRIVATE KEY-----",
        wrapped
    );
    RsaPrivateKey::from_pkcs1_pem(&pkcs1_pem).map_err(|e| {
        anyhow!(
            "invalid alipay private key (tried PKCS#8 and PKCS#1): {}",
            e
        )
    })
}

fn load_public_key(raw: &str) -> Result<RsaPublicKey> {
    let trimmed = raw.trim();
    if trimmed.contains("BEGIN PUBLIC KEY") {
        return RsaPublicKey::from_public_key_pem(trimmed)
            .map_err(|e| anyhow!("invalid alipay public key: {}", e));
    }
    let cleaned = normalize_key_input(trimmed);
    let wrapped = wrap_base64_64(&cleaned);
    let pem = format!(
        "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----",
        wrapped
    );
    RsaPublicKey::from_public_key_pem(&pem).map_err(|e| anyhow!("invalid alipay public key: {}", e))
}

pub struct AlipayClient {
    config: BillingConfig,
    http: reqwest::Client,
}

impl AlipayClient {
    pub fn new(config: BillingConfig) -> Self {
        Self {
            config,
            http: reqwest::Client::new(),
        }
    }

    pub fn enabled(&self) -> bool {
        !self.config.alipay_app_id.trim().is_empty()
            && !self.config.alipay_private_key.trim().is_empty()
            && !self.config.alipay_public_key.trim().is_empty()
    }

    pub fn sign(&self, params: &[(String, String)]) -> Result<String> {
        let mut sorted = params.to_vec();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        // Request signing excludes ONLY `sign` itself — `sign_type` is part of
        // the signed content (unlike notify verification, which excludes both).
        let data_to_sign = sorted
            .iter()
            .filter(|(k, _)| k != "sign")
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&");

        let priv_key = load_private_key(&self.config.alipay_private_key)?;
        let signing_key = SigningKey::<Sha256>::new(priv_key);
        let signature = signing_key.sign(data_to_sign.as_bytes());
        Ok(base64::engine::general_purpose::STANDARD.encode(signature.to_bytes()))
    }

    pub fn verify_signature(
        &self,
        params: &[(String, String)],
        signature_base64: &str,
    ) -> Result<()> {
        let mut sorted = params.to_vec();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        // Alipay async-notify verification excludes BOTH `sign` and `sign_type`.
        let data_to_sign = sorted
            .iter()
            .filter(|(k, _)| k != "sign" && k != "sign_type")
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&");

        let pub_key = load_public_key(&self.config.alipay_public_key)?;
        let verifying_key = VerifyingKey::<Sha256>::new(pub_key);

        let sig_bytes = base64::engine::general_purpose::STANDARD
            .decode(signature_base64)
            .map_err(|e| anyhow!("invalid signature base64: {}", e))?;
        let sig = rsa::pkcs1v15::Signature::try_from(sig_bytes.as_slice())
            .map_err(|e| anyhow!("invalid signature bytes: {}", e))?;

        verifying_key
            .verify(data_to_sign.as_bytes(), &sig)
            .map_err(|e| anyhow!("alipay signature verification failed: {}", e))
    }

    /// Signed openapi call. Common params go in the URL query string (Alipay
    /// requirement); `biz_content` is JSON in that same query map.
    async fn gateway_call(
        &self,
        method: &str,
        biz_content: serde_json::Value,
        extra: &[(&str, String)],
    ) -> Result<serde_json::Value> {
        if !self.config.alipay_enabled() {
            bail!("alipay_billing_unconfigured");
        }

        // Alipay expects Beijing time (UTC+8) regardless of server timezone.
        let timestamp = chrono::Utc::now()
            .with_timezone(&chrono::FixedOffset::east_opt(8 * 3600).expect("UTC+8 is valid"))
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();

        let mut params = vec![
            ("app_id".to_string(), self.config.alipay_app_id.clone()),
            ("method".to_string(), method.to_string()),
            ("charset".to_string(), "utf-8".to_string()),
            ("sign_type".to_string(), "RSA2".to_string()),
            ("timestamp".to_string(), timestamp),
            ("version".to_string(), "1.0".to_string()),
            ("biz_content".to_string(), biz_content.to_string()),
        ];
        for (k, v) in extra {
            params.push(((*k).to_string(), v.clone()));
        }

        let sign = self.sign(&params)?;
        params.push(("sign".to_string(), sign));

        let response = self
            .http
            .post(&self.config.alipay_gateway_url)
            // Alipay requires the common params (charset, sign, …) in the URL
            // query string, not the POST form body — otherwise it answers
            // "验签出错，请确认charset参数放在了URL查询字符串中".
            .query(&params)
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            bail!("alipay_gateway_http_failed method={method}: {body}");
        }
        serde_json::from_str(&body)
            .map_err(|e| anyhow!("alipay gateway response not json: {e}; body={body}"))
    }

    pub async fn create_precreate_order(
        &self,
        amount: &str,
        subject: &str,
        order_id: &str,
        notify_url: &str,
    ) -> Result<String> {
        let json = self
            .gateway_call(
                "alipay.trade.precreate",
                serde_json::json!({
                    "out_trade_no": order_id,
                    "total_amount": amount,
                    "subject": subject,
                }),
                &[("notify_url", notify_url.to_string())],
            )
            .await?;

        let resp = json
            .get("alipay_trade_precreate_response")
            .ok_or_else(|| anyhow!("alipay response missing precreate response: {}", json))?;

        let code = resp.get("code").and_then(|c| c.as_str()).unwrap_or("");
        if code != "10000" {
            let sub_msg = resp.get("sub_msg").and_then(|m| m.as_str()).unwrap_or("");
            bail!("alipay precreate failed: {}", sub_msg);
        }

        let qr_code = resp
            .get("qr_code")
            .and_then(|q| q.as_str())
            .ok_or_else(|| anyhow!("alipay response missing qr_code"))?
            .to_string();

        Ok(qr_code)
    }

    /// Active reconciliation for F2F QR: when async notify is delayed/failed,
    /// poll `alipay.trade.query` by merchant `out_trade_no`.
    ///
    /// Returns `Some((trade_status, paid_cents))` when Alipay knows the trade;
    /// `None` when the trade is not found yet (buyer has not paid / QR still open).
    pub async fn query_trade(&self, out_trade_no: &str) -> Result<Option<(String, i64)>> {
        let json = self
            .gateway_call(
                "alipay.trade.query",
                serde_json::json!({ "out_trade_no": out_trade_no }),
                &[],
            )
            .await?;

        let resp = json
            .get("alipay_trade_query_response")
            .ok_or_else(|| anyhow!("alipay response missing trade.query response: {}", json))?;

        let code = resp.get("code").and_then(|c| c.as_str()).unwrap_or("");
        // ACQ.TRADE_NOT_EXIST — buyer has not completed payment yet.
        if code == "40004" {
            let sub = resp.get("sub_code").and_then(|c| c.as_str()).unwrap_or("");
            if sub == "ACQ.TRADE_NOT_EXIST" {
                return Ok(None);
            }
        }
        if code != "10000" {
            let sub_msg = resp.get("sub_msg").and_then(|m| m.as_str()).unwrap_or("");
            bail!("alipay trade.query failed: {sub_msg}");
        }

        let trade_status = resp
            .get("trade_status")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string();
        let paid_cents = crate::types::BillingConfig::decimal_price_to_cents(
            resp.get("total_amount")
                .and_then(|v| v.as_str())
                .unwrap_or_default(),
        );
        Ok(Some((trade_status, paid_cents)))
    }

    /// Alipay agreement page sign URL for cycle deduction.
    ///
    /// The browser is redirected to this URL; Alipay returns the user to
    /// `return_url` and posts `dut_user_sign` notifications to `notify_url`.
    #[allow(clippy::too_many_arguments)]
    pub async fn agreement_sign_url(
        &self,
        external_agreement_no: &str,
        amount_fen: i64,
        period_months: u32,
        sign_scene: &str,
        return_url: &str,
        notify_url: &str,
    ) -> Result<String> {
        let period_months = period_months.max(1);
        let mut params = vec![
            ("app_id".to_string(), self.config.alipay_app_id.clone()),
            (
                "method".to_string(),
                "alipay.user.agreement.page.sign".to_string(),
            ),
            ("charset".to_string(), "utf-8".to_string()),
            ("sign_type".to_string(), "RSA2".to_string()),
            ("version".to_string(), "1.0".to_string()),
            (
                "timestamp".to_string(),
                chrono::Utc::now()
                    .with_timezone(&chrono::FixedOffset::east_opt(8 * 3600).expect("UTC+8"))
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            ),
            ("notify_url".to_string(), notify_url.to_string()),
            ("return_url".to_string(), return_url.to_string()),
            (
                "biz_content".to_string(),
                serde_json::json!({
                    "product_code": "CYCLE_PAY_AUTH",
                    "personal_product_code": "CYCLE_PAY_AUTH_P",
                    "sign_scene": sign_scene,
                    "external_agreement_no": external_agreement_no,
                    "period_rule_params": {
                        "period_type": "MONTH",
                        "period": period_months,
                        "execute_time": chrono::Utc::now()
                            .with_timezone(&chrono::FixedOffset::east_opt(8 * 3600).expect("UTC+8"))
                            .format("%Y-%m-%d")
                            .to_string(),
                        "single_amount": amount_from_fen(amount_fen),
                    }
                })
                .to_string(),
            ),
        ];
        let sign = self.sign(&params)?;
        params.push(("sign".to_string(), sign));
        let mut url = reqwest::Url::parse(&self.config.alipay_gateway_url)?;
        {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in &params {
                pairs.append_pair(key, value);
            }
        }
        Ok(url.to_string())
    }

    /// Charge an existing cycle agreement with `alipay.trade.pay`.
    pub async fn pay_with_agreement(
        &self,
        agreement_no: &str,
        out_trade_no: &str,
        amount_fen: i64,
        subject: &str,
        notify_url: &str,
    ) -> Result<serde_json::Value> {
        let json = self
            .gateway_call(
                "alipay.trade.pay",
                serde_json::json!({
                    "out_trade_no": out_trade_no,
                    "total_amount": amount_from_fen(amount_fen),
                    "subject": subject,
                    "product_code": "CYCLE_PAY_AUTH",
                    "scene": "deduct_pay",
                    "auth_code": agreement_no,
                }),
                &[("notify_url", notify_url.to_string())],
            )
            .await?;
        let resp = json
            .get("alipay_trade_pay_response")
            .ok_or_else(|| anyhow!("alipay response missing trade.pay response: {}", json))?;
        let code = resp.get("code").and_then(|c| c.as_str()).unwrap_or("");
        if code != "10000" {
            let sub_msg = resp.get("sub_msg").and_then(|m| m.as_str()).unwrap_or("");
            bail!("alipay trade.pay failed: {}", sub_msg);
        }
        Ok(resp.clone())
    }

    pub async fn unsign_agreement(
        &self,
        agreement_no: &str,
        notify_url: &str,
    ) -> Result<serde_json::Value> {
        let json = self
            .gateway_call(
                "alipay.user.agreement.unsign",
                serde_json::json!({ "agreement_no": agreement_no }),
                &[("notify_url", notify_url.to_string())],
            )
            .await?;
        let resp = json
            .get("alipay_user_agreement_unsign_response")
            .ok_or_else(|| {
                anyhow!(
                    "alipay response missing agreement.unsign response: {}",
                    json
                )
            })?;
        let code = resp.get("code").and_then(|c| c.as_str()).unwrap_or("");
        if code != "10000" {
            let sub_msg = resp.get("sub_msg").and_then(|m| m.as_str()).unwrap_or("");
            bail!("alipay agreement.unsign failed: {}", sub_msg);
        }
        Ok(resp.clone())
    }

    /// Verify an Alipay async notification and return its form fields as JSON.
    /// This is intentionally side-effect free; callers decide what to update.
    pub fn verify_notify(&self, raw: &[u8]) -> Result<serde_json::Value> {
        let text = String::from_utf8_lossy(raw);
        let mut params = Vec::new();
        for part in text.split('&') {
            if let Some((key, value)) = part.split_once('=') {
                params.push((
                    crate::service::percent_decode(key),
                    crate::service::percent_decode(value),
                ));
            }
        }
        let sign = params
            .iter()
            .find(|(key, _)| key == "sign")
            .map(|(_, value)| value.as_str())
            .unwrap_or_default();
        if sign.is_empty() {
            bail!("missing alipay signature");
        }
        self.verify_signature(&params, sign)?;
        let map: serde_json::Map<String, serde_json::Value> = params
            .into_iter()
            .map(|(key, value)| (key, serde_json::Value::String(value)))
            .collect();
        let value = serde_json::Value::Object(map);
        let app_id = value
            .get("app_id")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        if app_id.is_empty() || app_id != self.config.alipay_app_id.trim() {
            bail!("alipay notify app_id mismatch");
        }
        Ok(value)
    }
}

#[cfg(test)]
mod cycle_tests {
    use super::*;
    use rsa::pkcs8::{EncodePrivateKey, EncodePublicKey, LineEnding};

    fn test_config() -> BillingConfig {
        let mut rng = rand::thread_rng();
        let private = RsaPrivateKey::new(&mut rng, 2048).expect("key");
        let public = RsaPublicKey::from(&private);
        BillingConfig {
            alipay_app_id: "2021000000000000".to_string(),
            alipay_private_key: private
                .to_pkcs8_pem(LineEnding::LF)
                .expect("private pem")
                .to_string(),
            alipay_public_key: public
                .to_public_key_pem(LineEnding::LF)
                .expect("public pem"),
            alipay_gateway_url: "https://openapi.alipay.com/gateway.do".to_string(),
            ..BillingConfig::default()
        }
    }

    #[tokio::test]
    async fn agreement_url_has_cycle_product_and_signature() {
        let client = AlipayClient::new(test_config());
        let url = client
            .agreement_sign_url(
                "semdex-ext-1",
                1990,
                1,
                "INDUSTRY|GENERAL",
                "https://semdex.example/return",
                "https://semdex.example/notify",
            )
            .await
            .expect("url");
        let parsed = reqwest::Url::parse(&url).expect("url");
        let params: std::collections::HashMap<_, _> = parsed.query_pairs().into_owned().collect();
        assert_eq!(
            params.get("method").map(String::as_str),
            Some("alipay.user.agreement.page.sign")
        );
        assert!(params.get("sign").is_some_and(|s| !s.is_empty()));
        assert!(params["biz_content"].contains("CYCLE_PAY_AUTH"));
        assert!(params["biz_content"].contains("19.90"));
    }

    #[test]
    fn verify_notify_rejects_tampered_payload() {
        let client = AlipayClient::new(test_config());
        let params = vec![
            ("app_id".to_string(), "2021000000000000".to_string()),
            ("notify_id".to_string(), "notify-1".to_string()),
            ("agreement_no".to_string(), "agreement-1".to_string()),
            ("status".to_string(), "NORMAL".to_string()),
        ];
        let signature = client.sign(&params).expect("sign");
        let mut url = reqwest::Url::parse("https://example.test/notify").unwrap();
        {
            let mut query = url.query_pairs_mut();
            for (key, value) in &params {
                query.append_pair(key, value);
            }
            query.append_pair("sign", &signature);
        }
        let raw = url.query().unwrap().as_bytes().to_vec();
        let event = client.verify_notify(&raw).expect("verify");
        assert_eq!(event["agreement_no"], "agreement-1");

        let mut tampered = raw.clone();
        tampered.extend_from_slice(b"&status=STOP");
        assert!(client.verify_notify(&tampered).is_err());
    }
}
