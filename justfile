app-name := "rs-project-startup"
app-description := "A framework for quickly starting a Rust project"
app-version := env('app_version', 'dev')
app-name-underscore := replace(replace(app-name, "-", "_"), " ", "_")
sidecar-rev := "fb797af54e729a2a0a0ca96919a9171829e736fd"

default:
    @just --list --unsorted

init-project-from-template:
    @sed -i.bak \
      -e 's/^name = "rs-project-startup"/name = "{{ app-name }}"/' \
      -e 's/^description = "A framework for quickly starting a Rust project"/description = "{{ app-description }}"/' \
      -e '/^authors *=/d' -e '/^homepage *=/d' -e '/^repository *=/d' -e '/^license *=/d' \
      -e 's|^members = \["crates/sidecar"\]|members = []|' \
      -e 's|^sidecar = { path = "crates/sidecar" }|sidecar = { git = "https://github.com/zunkk/rs-project-startup.git", package = "sidecar", rev = "{{ sidecar-rev }}" }|' Cargo.toml
    @sed -i.bak 's/^app-name := "rs-project-startup"/app-name := "{{ app-name }}"/' justfile
    @sed -i.bak 's/rs_project_startup/{{ app-name-underscore }}/g' src/bin/export_openapi.rs
    @rm Cargo.toml.bak justfile.bak src/bin/export_openapi.rs.bak
    @cargo update --workspace

init:
    @cargo install cargo-nextest --locked
    @brew install openapi-generator

fmt:
    @cargo +nightly fmt --all

clippy:
    @cargo clippy --fix --all --all-features --allow-staged --allow-dirty --workspace

fix:
    @cargo fix --allow-staged --allow-no-vcs --workspace

opt-code: fix clippy fmt

check:
    @cargo check --workspace

test:
    @cargo nextest run --workspace --bins --lib --tests --examples --no-fail-fast

generate-openapi-client:
    @cargo run --bin export_openapi
    @rm -rf target/openapi-client
    @openapi-generator generate \
      -i openapi.json \
      -g rust \
      -o target/openapi-client \
      --additional-properties=library=reqwest,supportAsync=true,supportMiddleware=true,useSingleRequestParameter=true
    @rm -rf src/api/http/client/apis
    @cp -r target/openapi-client/src/apis src/api/http/client/apis
    @rm -rf src/api/http/client/models
    @cp -r target/openapi-client/src/models src/api/http/client/models
    @rm -rf target/openapi-client
    @find src/api/http/client/models -type f -name '*.rs' -exec sh -c 'for file in "$@"; do sed -i "" -e "s/use crate::models;/use super::super::models;/g" "$file"; done' sh {} +
    @find src/api/http/client/apis -type f -name '*_api.rs' -exec sed -i '' \
      -e 's/use crate::{apis::ResponseContent, models};/use super::super::models;/' \
      -e 's/use super::{Error, configuration, ContentType};/use super::{configuration, ContentType, Error, ResponseContent};/' {} +

build:
    @APP_VERSION={{ quote(app-version) }} bash build-support/build.sh {{ quote(app-name) }} debug

release:
    @APP_VERSION={{ quote(app-version) }} bash build-support/build.sh {{ quote(app-name) }} release

package: release
    @bash build-support/build.sh package {{ quote(app-name) }} native {{ quote(app-name + "-" + app-version + ".tar.gz") }}

package-dev: build
    rm -f ./deploy/tools/bin/app
    mv ./{{ app-name }} ./deploy/tools/bin/app

release-linux-amd64:
    @APP_VERSION={{ quote(app-version) }} bash build-support/build.sh {{ quote(app-name) }} linux-amd64

release-linux-arm64:
    @APP_VERSION={{ quote(app-version) }} bash build-support/build.sh {{ quote(app-name) }} linux-arm64

package-linux-amd64: release-linux-amd64
    @bash build-support/build.sh package {{ quote(app-name + "-linux-amd64") }} linux-amd64 {{ quote(app-name + "-" + app-version + "-linux-amd64.tar.gz") }}

package-linux-arm64: release-linux-arm64
    @bash build-support/build.sh package {{ quote(app-name + "-linux-arm64") }} linux-arm64 {{ quote(app-name + "-" + app-version + "-linux-arm64.tar.gz") }}
