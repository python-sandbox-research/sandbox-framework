# Releases

Use the same X.Y.Z version for the Rust crate and the Python distribution. Start with `0.1.0`. Choose the next number based on the largest change visible to users of either package.

| Change | Example |
| --- | --- |
| Bug fix or backwards-compatible addition before 1.0 | 0.1.0 → 0.1.1 |
| Breaking change before 1.0 | 0.1.1 → 0.2.0 |
| First stable public API | 0.2.0 → 1.0.0 |
| Fix, compatible feature or breaking change after 1.0 | 1.0.1, 1.1.0 or 2.0.0 |

Changes to CI and internal refactors can wait for the next release.

## One-time setup

1. In GitHub, create environments `crates-io` and `pypi` for `python-sandbox-research/sandbox-framework`. Limit deployments to release tags and restrict who can push tags matching `v*`.
2. In [PyPI publishing settings](https://pypi.org/manage/account/publishing/), add a pending publisher for project `sandbox-framework`, owner `python-sandbox-research`, repository `sandbox-framework`, workflow `release.yml`, environment `pypi`.
3. For the first release, set the GitHub environment secret `CARGO_REGISTRY_TOKEN` in `crates-io` to a short-lived [crates.io token](https://crates.io/settings/tokens) with permission to publish a new crate. Keep it out of the repository.
4. After the first release, configure [Trusted Publishing](https://crates.io/docs/trusted-publishing) for the crate using the same owner, repository and workflow and the `crates-io` environment. Remove the GitHub secret and revoke the initial token. Subsequent releases use OIDC.

## Publish

1. Set the version in `Cargo.toml` and `python/Cargo.toml`. Maturin reads the Python version from the second manifest.
2. Run `cargo check` and `cargo check --manifest-path python/Cargo.toml` from the standalone framework checkout. Include both updated lockfiles in the release commit.
3. After CI passes on main, tag the exact commit and push that tag. For the first release use `git tag v0.1.0` and `git push origin v0.1.0`.
4. The release workflow checks both versions against the tag, tests the source distribution and wheels, publishes the crate, then uploads the Python distributions. If PyPI fails after crates.io succeeds, re-run only the failed jobs. Use a new version for code changes after publication.
