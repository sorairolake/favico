// SPDX-FileCopyrightText: 2024 Shun Sakai
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod utils;

use std::{env, fs};

use predicates::prelude::predicate;

use crate::utils::command;

#[test]
fn basic_generate() {
    let out_dir = tempfile::tempdir().unwrap();
    let out_dir = out_dir.path();
    command::command()
        .arg("-o")
        .arg(out_dir)
        .arg("data/input/input.png")
        .assert()
        .success();
    assert_eq!(
        image::open(out_dir.join("android-chrome-192x192.png"))
            .unwrap()
            .into_rgba8(),
        image::open("tests/data/output/android-chrome-192x192.png")
            .unwrap()
            .into_rgba8()
    );
    assert_eq!(
        image::open(out_dir.join("android-chrome-512x512.png"))
            .unwrap()
            .into_rgba8(),
        image::open("tests/data/output/android-chrome-512x512.png")
            .unwrap()
            .into_rgba8()
    );
    assert_eq!(
        image::open(out_dir.join("apple-touch-icon.png"))
            .unwrap()
            .into_rgba8(),
        image::open("tests/data/output/apple-touch-icon.png")
            .unwrap()
            .into_rgba8()
    );
    assert_eq!(
        image::open(out_dir.join("favicon-16x16.png"))
            .unwrap()
            .into_rgba8(),
        image::open("tests/data/output/favicon-16x16.png")
            .unwrap()
            .into_rgba8()
    );
    assert_eq!(
        image::open(out_dir.join("favicon-32x32.png"))
            .unwrap()
            .into_rgba8(),
        image::open("tests/data/output/favicon-32x32.png")
            .unwrap()
            .into_rgba8()
    );
    assert!(out_dir.join("favicon.ico").exists());
    assert_eq!(
        fs::read_to_string(out_dir.join("site.webmanifest")).unwrap(),
        include_str!("data/output/site.webmanifest")
    );
}

#[test]
fn generate_without_out_dir() {
    let current_dir = env::current_dir().unwrap();
    let out_dir = tempfile::tempdir().unwrap();
    let out_dir = out_dir.path();
    command::command()
        .arg(current_dir.join("tests/data/input/input.png"))
        .current_dir(out_dir)
        .assert()
        .success();
    assert!(out_dir.join("android-chrome-192x192.png").exists());
    assert!(out_dir.join("android-chrome-512x512.png").exists());
    assert!(out_dir.join("apple-touch-icon.png").exists());
    assert!(out_dir.join("favicon-16x16.png").exists());
    assert!(out_dir.join("favicon-32x32.png").exists());
    assert!(out_dir.join("favicon.ico").exists());
    assert!(out_dir.join("site.webmanifest").exists());
}

#[test]
fn generate_from_non_existent_file() {
    let out_dir = tempfile::tempdir().unwrap();
    let out_dir = out_dir.path();
    let command = command::command()
        .arg("-o")
        .arg(out_dir)
        .arg("--filter")
        .arg("nearest")
        .arg("non_existent.txt")
        .assert()
        .failure()
        .code(66)
        .stderr(predicate::str::contains(
            "could not read data from non_existent.txt",
        ));
    if cfg!(windows) {
        command.stderr(predicate::str::contains(
            "The system cannot find the file specified. (os error 2)",
        ));
    } else {
        command.stderr(predicate::str::contains(
            "No such file or directory (os error 2)",
        ));
    }
}

#[test]
fn generate_bmp_ico() {
    let out_dir = tempfile::tempdir().unwrap();
    let out_dir = out_dir.path();
    let input = out_dir.join("test.png");
    let mut source = image::RgbaImage::from_pixel(48, 48, image::Rgba([255, 0, 0, 255]));
    source.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
    source.put_pixel(0, 47, image::Rgba([0, 255, 0, 128]));
    source.save(&input).unwrap();
    command::command()
        .arg("-o")
        .arg(out_dir)
        .arg("--filter")
        .arg("nearest")
        .arg(&input)
        .assert()
        .success();
    assert_eq!(
        image::open(out_dir.join("favicon.ico"))
            .unwrap()
            .into_rgba8(),
        source
    );
}

#[test]
fn generate_png_ico() {
    let out_dir = tempfile::tempdir().unwrap();
    let out_dir = out_dir.path();
    command::command()
        .arg("-o")
        .arg(out_dir)
        .arg("--png")
        .arg("--filter")
        .arg("nearest")
        .arg("data/input/input.png")
        .assert()
        .success();
    assert_eq!(
        fs::read(out_dir.join("favicon.ico"))
            .unwrap()
            .windows(8)
            .filter(|b| *b == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A])
            .count(),
        3
    );
}

#[test]
fn generate_with_filter() {
    {
        let out_dir = tempfile::tempdir().unwrap();
        let out_dir = out_dir.path();
        command::command()
            .arg("-o")
            .arg(out_dir)
            .arg("--filter")
            .arg("nearest")
            .arg("data/input/input.png")
            .assert()
            .success();
    }
    {
        let out_dir = tempfile::tempdir().unwrap();
        let out_dir = out_dir.path();
        command::command()
            .arg("-o")
            .arg(out_dir)
            .arg("--filter")
            .arg("triangle")
            .arg("data/input/input.png")
            .assert()
            .success();
    }
    {
        let out_dir = tempfile::tempdir().unwrap();
        let out_dir = out_dir.path();
        command::command()
            .arg("-o")
            .arg(out_dir)
            .arg("--filter")
            .arg("catmullrom")
            .arg("data/input/input.png")
            .assert()
            .success();
    }
    {
        let out_dir = tempfile::tempdir().unwrap();
        let out_dir = out_dir.path();
        command::command()
            .arg("-o")
            .arg(out_dir)
            .arg("--filter")
            .arg("gaussian")
            .arg("data/input/input.png")
            .assert()
            .success();
    }
    {
        let out_dir = tempfile::tempdir().unwrap();
        let out_dir = out_dir.path();
        command::command()
            .arg("-o")
            .arg(out_dir)
            .arg("--filter")
            .arg("lanczos3")
            .arg("data/input/input.png")
            .assert()
            .success();
    }
}

#[test]
fn generate_with_invalid_filter() {
    let out_dir = tempfile::tempdir().unwrap();
    let out_dir = out_dir.path();
    command::command()
        .arg("-o")
        .arg(out_dir)
        .arg("--filter")
        .arg("a")
        .arg("data/input/input.png")
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "invalid value 'a' for '--filter <FILTER>'",
        ));
}
