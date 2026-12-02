# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

## 0.1.1 — 2026-12-02

- Animated GIFs are decoded within the same memory limits as other images, and their frames together may take no more than 512 MB, so a small file with a huge canvas or many frames can't take all the memory.

## 0.1.0 — 2026-12-02

First release: the Laravel integration of intervention/image-laravel 4.1.1 and the core of Intervention Image 4.4.2 with a pure-Rust driver.
