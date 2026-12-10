use slint::android;

slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android::AndroidApp) {
    android::init(app).expect("Failed to initialize Slint Android backend");

    let main_window = MainWindow::new().expect("Failed to create main window");

    main_window.run().expect("Failed to run main window");
}
