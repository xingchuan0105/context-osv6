//! Platform voice input: MediaRecorder clip → `POST /api/v1/asr`
//! (DashScope `qwen3-asr-flash` behind the platform key). Unsupported or
//! insecure contexts hide the mic button; audio never persists client-side.
use leptos::prelude::*;

/// 录音上限：听写场景按短片段设计，超时自动收尾转写，避免忘记停录。
#[cfg(target_arch = "wasm32")]
const MAX_RECORD_MS: i32 = 90_000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VoicePhase {
    Idle,
    Recording,
    Transcribing,
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::MAX_RECORD_MS;
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Blob, FileReader, MediaRecorder, MediaStream, window};

    /// `on_audio(base64, format)` fires once when the clip is fully encoded;
    /// `on_error(key)` carries an i18n key for mic/encode failures.
    pub struct RecSession {
        recorder: MediaRecorder,
        stream: MediaStream,
        stop_timer: i32,
        _on_data: Closure<dyn FnMut(JsValue)>,
        _on_stop: Closure<dyn FnMut(JsValue)>,
    }

    impl RecSession {
        /// Stop recording; `on_stop` continues the encode → transcribe chain.
        pub fn stop(&self) {
            if let Some(window) = window() {
                window.clear_timeout_with_handle(self.stop_timer);
            }
            let _ = self.recorder.stop();
        }
    }

    impl Drop for RecSession {
        fn drop(&mut self) {
            let _ = self.recorder.stop();
            for track in self.stream.get_tracks().iter() {
                let _ = js_sys::Reflect::get(&track, &JsValue::from_str("stop"))
                    .and_then(|f| f.dyn_into::<js_sys::Function>())
                    .map(|f| f.call0(&track));
            }
            if let Some(window) = window() {
                window.clear_timeout_with_handle(self.stop_timer);
            }
        }
    }

    pub fn available() -> bool {
        let Some(window) = window() else { return false };
        if !window.is_secure_context() {
            return false;
        }
        if window.navigator().media_devices().is_err() {
            return false;
        }
        js_sys::Reflect::get(&window, &JsValue::from_str("MediaRecorder"))
            .map(|v| !v.is_undefined())
            .unwrap_or(false)
    }

    /// Resolve once getUserMedia succeeds and the recorder is armed. The
    /// returned session keeps the mic open until `stop()`/Drop.
    pub async fn record(
        on_audio: Rc<dyn Fn(Result<(String, String), &'static str>)>,
    ) -> Result<RecSession, &'static str> {
        let window = window().ok_or("chat.voiceErrorUnsupported")?;
        let devices = window
            .navigator()
            .media_devices()
            .map_err(|_| "chat.voiceErrorUnsupported")?;
        let constraints = web_sys::MediaStreamConstraints::new();
        constraints.set_audio(&JsValue::TRUE);
        let stream: MediaStream = JsFuture::from(
            devices
                .get_user_media_with_constraints(&constraints)
                .map_err(|_| "chat.voiceErrorMic")?,
        )
        .await
        .map_err(|_| "chat.voiceErrorMic")?
        .dyn_into()
        .map_err(|_| "chat.voiceErrorMic")?;

        let chunks: Rc<RefCell<Vec<Blob>>> = Rc::new(RefCell::new(Vec::new()));
        let recorder =
            MediaRecorder::new_with_media_stream(&stream)
                .map_err(|_| "chat.voiceErrorUnsupported")?;

        let on_data = {
            let chunks = chunks.clone();
            Closure::new(move |event: JsValue| {
                // BlobEvent.data — accessed via Reflect to avoid an extra feature.
                if let Ok(blob) = js_sys::Reflect::get(&event, &JsValue::from_str("data"))
                    && let Ok(blob) = blob.dyn_into::<Blob>()
                    && blob.size() > 0.0
                {
                    chunks.borrow_mut().push(blob);
                }
            })
        };

        let on_stop = {
            let chunks = chunks.clone();
            let on_audio = on_audio.clone();
            Closure::new(move |_: JsValue| {
                let parts = js_sys::Array::new();
                for blob in chunks.borrow().iter() {
                    parts.push(blob);
                }
                let Ok(blob) = Blob::new_with_blob_sequence(&parts) else {
                    on_audio(Err("chat.voiceErrorMic"));
                    return;
                };
                let format = blob
                    .type_()
                    .split(';')
                    .next()
                    .and_then(|mime| mime.split('/').nth(1))
                    .unwrap_or("webm")
                    .to_string();
                let Ok(reader) = FileReader::new() else {
                    on_audio(Err("chat.voiceErrorMic"));
                    return;
                };
                let on_load = {
                    let reader = reader.clone();
                    let on_audio = on_audio.clone();
                    Closure::<dyn FnMut(JsValue)>::new(move |_: JsValue| {
                        let result = reader
                            .result()
                            .ok()
                            .and_then(|v| v.as_string())
                            .and_then(|data_url| {
                                data_url.split_once(',').map(|(_, b64)| b64.to_string())
                            });
                        match result {
                            Some(b64) if !b64.is_empty() => on_audio(Ok((b64, format.clone()))),
                            _ => on_audio(Err("chat.voiceErrorEmpty")),
                        }
                    })
                };
                reader.set_onloadend(Some(on_load.as_ref().unchecked_ref()));
                on_load.forget();
                let _ = reader.read_as_data_url(&blob);
            })
        };

        recorder.set_ondataavailable(Some(on_data.as_ref().unchecked_ref()));
        recorder.set_onstop(Some(on_stop.as_ref().unchecked_ref()));
        recorder.start().map_err(|_| "chat.voiceErrorMic")?;

        // 长录音自动收尾：到达上限时由 session 自己 stop，复用同一条转写链。
        let stop_timer = {
            let recorder = recorder.clone();
            let cb = Closure::once(move || {
                let _ = recorder.stop();
            });
            let id = window
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    cb.as_ref().unchecked_ref(),
                    MAX_RECORD_MS,
                )
                .map_err(|_| "chat.voiceErrorMic")?;
            cb.forget(); // JS timer owns the callback; handle is cleared on stop/Drop.
            id
        };

        Ok(RecSession {
            recorder,
            stream,
            stop_timer,
            _on_data: on_data,
            _on_stop: on_stop,
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::rc::Rc;
    pub struct RecSession;
    impl RecSession {
        pub fn stop(&self) {}
    }
    pub fn available() -> bool {
        false
    }
    pub async fn record(
        _on_audio: Rc<dyn Fn(Result<(String, String), &'static str>)>,
    ) -> Result<RecSession, &'static str> {
        Err("chat.voiceErrorUnsupported")
    }
}

/// Mic state owned by the composer. On stop, the clip goes to `/api/v1/asr`
/// and the returned transcript is appended to `target`.
#[derive(Clone, Copy)]
pub struct SpeechInput {
    phase: RwSignal<VoicePhase>,
    error_key: RwSignal<Option<&'static str>>,
    session: StoredValue<Option<imp::RecSession>, LocalStorage>,
}

impl SpeechInput {
    pub fn new() -> Self {
        Self {
            phase: RwSignal::new(VoicePhase::Idle),
            error_key: RwSignal::new(None),
            session: StoredValue::new_local(None),
        }
    }

    pub fn available() -> bool {
        imp::available()
    }

    pub fn phase(&self) -> VoicePhase {
        self.phase.get()
    }

    pub fn error_key(&self) -> Option<&'static str> {
        self.error_key.get()
    }

    pub fn toggle(&self, lang: &'static str, target: RwSignal<String>) {
        match self.phase.get_untracked() {
            VoicePhase::Recording => {
                self.phase.set(VoicePhase::Transcribing);
                self.session.update_value(|slot| {
                    if let Some(session) = slot.take() {
                        session.stop(); // on_stop → encode → on_audio
                    }
                });
            }
            VoicePhase::Transcribing => {}
            VoicePhase::Idle => {
                self.error_key.set(None);
                let phase = self.phase;
                let error_key = self.error_key;
                let session_store = self.session;
                let on_audio = std::rc::Rc::new(
                    move |result: Result<(String, String), &'static str>| {
                        let (b64, format) = match result {
                            Ok(ok) => ok,
                            Err(key) => {
                                error_key.set(Some(key));
                                phase.set(VoicePhase::Idle);
                                return;
                            }
                        };
                        let token = web_sdk::read_browser_auth()
                            .map(|a| a.token)
                            .unwrap_or_default();
                        let client =
                            web_sdk::BrowserRestClient::new(&crate::api_base::poc_api_base(), Some(token));
                        leptos::task::spawn_local(async move {
                            match client.transcribe_audio(&b64, &format, Some(lang)).await {
                                Ok(text) if !text.trim().is_empty() => {
                                    let text = text.trim().to_string();
                                    target.update(|v| {
                                        if !v.is_empty() && !v.ends_with(' ') {
                                            v.push(' ');
                                        }
                                        v.push_str(&text);
                                    });
                                }
                                Ok(_) => error_key.set(Some("chat.voiceErrorEmpty")),
                                Err(_) => error_key.set(Some("chat.voiceErrorUpload")),
                            }
                            phase.set(VoicePhase::Idle);
                        });
                    },
                );
                leptos::task::spawn_local(async move {
                    match imp::record(on_audio).await {
                        Ok(rec) => {
                            session_store.set_value(Some(rec));
                            phase.set(VoicePhase::Recording);
                        }
                        Err(key) => {
                            error_key.set(Some(key));
                            phase.set(VoicePhase::Idle);
                        }
                    }
                });
            }
        }
    }
}
