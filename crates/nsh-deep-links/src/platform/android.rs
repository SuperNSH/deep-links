use std::sync::OnceLock;

use jni::{
    Env, JValueOwned, JavaVM, jni_sig, jni_str,
    objects::{JObject, JString},
    signature::MethodSignature,
    strings::JNIStr,
    sys::jobject,
};

use crate::{
    backend::{Backend, BackendFuture},
    error::{DeepLinksError, ErrorKind},
    inbox::Inbox,
    links::LinkKind,
};

use super::core_links;

const ACTION_VIEW: &str = "android.intent.action.VIEW";

static CANCELS: Inbox = Inbox::new();

pub(crate) struct NativeBackend;

impl Backend for NativeBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        Box::pin(async {
            if let Some(url) = launch_app_link().await? {
                return Ok(Some(url));
            }
            Ok(core_links::launch_url().await)
        })
    }

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        core_links::next_with(&CANCELS, false)
    }

    fn cancel_wait(&self) {
        CANCELS.cancel();
    }

    fn web_link_kind(&self) -> Option<LinkKind> {
        Some(LinkKind::App)
    }
}

fn backend_error() -> DeepLinksError {
    DeepLinksError::new(ErrorKind::Backend)
}

impl From<jni::errors::Error> for DeepLinksError {
    fn from(_: jni::errors::Error) -> Self {
        backend_error()
    }
}

#[derive(Clone, Copy)]
struct Ptrs {
    vm: *mut jni::sys::JavaVM,
    context: jobject,
}

// SAFETY: ndk-context keeps the VM and the context's global reference for the whole process;
unsafe impl Send for Ptrs {}
unsafe impl Sync for Ptrs {}

static ANDROID: OnceLock<Option<Ptrs>> = OnceLock::new();

fn pointers() -> Option<Ptrs> {
    *ANDROID.get_or_init(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let probe = std::panic::catch_unwind(ndk_context::android_context);
        std::panic::set_hook(previous);
        probe.ok().map(|context| Ptrs {
            vm: context.vm().cast(),
            context: context.context().cast(),
        })
    })
}

async fn launch_app_link() -> Result<Option<String>, DeepLinksError> {
    let Some(ptrs) = pointers() else {
        return Ok(None);
    };
    nsh_core::prelude::blocking(move || read_launch_intent(ptrs))
        .await
        .map_err(|_| backend_error())?
}

fn read_launch_intent(ptrs: Ptrs) -> Result<Option<String>, DeepLinksError> {
    // SAFETY: the VM pointer came from ndk-context, which keeps the VM for the process; the
    let vm = unsafe { JavaVM::from_raw(ptrs.vm) };
    vm.attach_current_thread(|env| -> Result<Option<String>, DeepLinksError> {
        // SAFETY: ndk-context holds this global reference for the process; it is only borrowed.
        let context = unsafe { JObject::from_raw(env, ptrs.context) };
        env.with_local_frame(16, |env| {
            let activity = env
                .is_instance_of(&context, jni_str!("android/app/Activity"))
                .map_err(|_| {
                    env.exception_clear();
                    backend_error()
                })?;
            if !activity {
                return Ok(None);
            }
            let intent = call(
                env,
                &context,
                jni_str!("getIntent"),
                jni_sig!("()Landroid/content/Intent;"),
            )?
            .l()
            .map_err(|_| backend_error())?;
            if intent.is_null() {
                return Ok(None);
            }
            let action = string_of(
                env,
                &intent,
                jni_str!("getAction"),
                jni_sig!("()Ljava/lang/String;"),
            )?;
            if action.as_deref() != Some(ACTION_VIEW) {
                return Ok(None);
            }
            let data = string_of(
                env,
                &intent,
                jni_str!("getDataString"),
                jni_sig!("()Ljava/lang/String;"),
            )?;
            Ok(data.filter(|url| {
                let lower = url.to_ascii_lowercase();
                lower.starts_with("https:") || lower.starts_with("http:")
            }))
        })
    })
}

fn call<'local>(
    env: &mut Env<'local>,
    obj: &JObject<'_>,
    name: &JNIStr,
    sig: MethodSignature<'static, 'static>,
) -> Result<JValueOwned<'local>, DeepLinksError> {
    env.call_method(obj, name, sig, &[]).map_err(|_| {
        env.exception_clear();
        backend_error()
    })
}

fn string_of(
    env: &mut Env<'_>,
    obj: &JObject<'_>,
    name: &JNIStr,
    sig: MethodSignature<'static, 'static>,
) -> Result<Option<String>, DeepLinksError> {
    let value = call(env, obj, name, sig)?
        .l()
        .map_err(|_| backend_error())?;
    if value.is_null() {
        return Ok(None);
    }
    let text: JString<'_> = env
        .cast_local::<JString>(value)
        .map_err(|_| backend_error())?;
    let chars = text.mutf8_chars(env).map_err(|_| {
        env.exception_clear();
        backend_error()
    })?;
    Ok(Some(String::from(chars)))
}
