// Copyright 2025 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file).

use accesskit::{ActionHandler, ActivationHandler, DeactivationHandler, Rect, TreeUpdate};
use accesskit_android::{
    InjectingAdapter,
    jni::{self, JavaVM, jni_sig, jni_str, objects::JObject},
};
use android_activity::AndroidApp;

pub struct Adapter {
    adapter: InjectingAdapter,
}

impl Adapter {
    pub fn new(
        android_app: &AndroidApp,
        activation_handler: impl 'static + ActivationHandler + Send,
        action_handler: impl 'static + ActionHandler + Send,
        _deactivation_handler: impl 'static + DeactivationHandler,
    ) -> Self {
        let vm = unsafe { JavaVM::from_raw(android_app.vm_as_ptr().cast()) };
        let adapter = vm
            .attach_current_thread(|env| -> jni::errors::Result<_> {
                // `AndroidApp` owns this reference, so it must not be deleted here.
                // `JObject` doesn't delete the reference it wraps when dropped.
                let activity =
                    unsafe { JObject::from_raw(env, android_app.activity_as_ptr().cast()) };
                let view = env
                    .get_field(
                        &activity,
                        jni_str!(jni = accesskit_android::jni, "mSurfaceView"),
                        jni_sig!(
                            jni = accesskit_android::jni,
                            "Lcom/google/androidgamesdk/GameActivity$InputEnabledSurfaceView;"
                        ),
                    )?
                    .l()?;
                Ok(InjectingAdapter::new(
                    env,
                    &view,
                    activation_handler,
                    action_handler,
                ))
            })
            .unwrap();
        Self { adapter }
    }

    pub fn update_if_active(&mut self, updater: impl FnOnce() -> TreeUpdate) {
        self.adapter.update_if_active(updater);
    }

    pub fn set_focus(&mut self, _is_focused: bool) {}

    pub fn set_window_bounds(&mut self, _outer_bounds: Rect, _inner_bounds: Rect) {}
}
