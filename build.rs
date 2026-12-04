// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile()
            .expect("failed to compile Windows icon resource");
    }
}
