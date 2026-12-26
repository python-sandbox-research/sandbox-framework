# sandbox-framework

This library coordinates code analysis, execution and session updates. The caller supplies the executor. The framework passes it a filtered execution plan, validates changes and saves the session only after a successful run.

The executor is responsible for process isolation and file access enforcement. Use a separate sandbox for untrusted code.

## Rust

Add the crate with `cargo add sandbox-framework`. Enable the optional `serde` feature to serialize access policies.

Use `sandbox_framework::sandbox(analyzer, controller, executor)` to build a pipeline. Call `execute(&mut sessions, &job).await` with your session repository and execution job. The included `CodeAnalyzer` is a test double. It returns the supplied report for any source. Implement `Analyzer` to inspect source code.

## Analysis contract

`AnalysisResult` describes possible effects before the controller checks permissions.
In Rust, add `..Default::default()` to existing report literals to initialize the new fields.

| Field | Meaning |
|---|---|
| `inputs` | Previous values that some execution path may read before replacing them |
| `writes`, `files` | Possible changes and file requests |
| `requirements` | Assumptions about existing bindings, types or exportable values |
| `runtime_id` | Optional build identifier for runtime-specific reports |
| `diagnostics` | Informational findings with an optional module, UTF-8 byte range and call chain |
| `gaps` | Reachable operations the analyzer could not cover, each with a reason and diagnostic |

An analyzer can return a partial report for inspection. Any gap stops `Sandbox::execute` before planning, execution or saving. Rust callers can downcast the error to `analysis::analysis_result::IncompleteAnalysis` and inspect its `report`. The Python binding raises `IncompleteAnalysisError`, a subclass of `PermissionError`. Diagnostics alone do not block planning.

A complete report still needs a controller that can verify its assumptions. The built-in `StateController` checks that a required binding exists and is readable. This check alone does not copy the value into the projection. The controller rejects pinned builds, type or export checks and dictionary-key access because it currently handles only opaque, whole-variable values. Custom controllers must verify all requirements they receive.

## Python

Install with `python -m pip install sandbox-framework` on CPython 3.10 or later. This example uses a synchronous test executor that returns a known result.

```python
from sandbox_framework import (
    AccessPolicy,
    AnalysisResult,
    ExecutionJob,
    ExecutionResult,
    SessionContext,
    execute,
)

job = ExecutionJob("total = price * 2", "python", "3.13", "orders")
session = SessionContext(
    state={"price": b"21", "private": b"hidden"},
    permissions=AccessPolicy(read=("price",), write=("total",)),
)
analysis = AnalysisResult(inputs=("price", "private"), writes=("total",))


def executor(job, plan):
    assert plan.projection == {"price": b"21"}
    return ExecutionResult(stdout="42\n", projection={"total": b"42"})


result = execute(job, executor, session=session, analysis=analysis)
assert result.exit_code == 0
assert session.state["total"] == b"42"
```

The Python binding accepts variable names and file requests. A file request is a pair such as `("items", "read")`. Valid modes are `read`, `write` and `read_write`. State values are bytes. An unauthorized update raises `PermissionError`. A nonzero exit code leaves the session unchanged.

## Development

From a standalone checkout, run the Rust tests and install the Python binding in a virtual environment.

```sh
cargo test --locked
cargo test --locked --all-features
python -m pip install .
python -m unittest discover -s python/tests -v
```
