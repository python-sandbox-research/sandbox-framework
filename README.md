# sandbox-framework

This library coordinates code analysis, execution and session updates. The caller supplies the executor. The framework passes it a filtered execution plan, validates changes and saves the session only after a successful run.

The executor is responsible for process isolation and file access enforcement. Use a separate sandbox for untrusted code.

## Rust

Add the crate with `cargo add sandbox-framework`. Enable the optional `serde` feature to serialize access policies.

Use `sandbox_framework::sandbox(analyzer, controller, executor)` to build a pipeline. Call `execute(&mut sessions, &job).await` with your session repository and execution job. The included `CodeAnalyzer` returns the analysis you provide. Implement `Analyzer` to inspect source code dynamically.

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
