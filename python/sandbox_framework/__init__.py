from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Literal
from uuid import UUID, uuid4

from . import _native
from ._native import IncompleteAnalysisError as IncompleteAnalysisError

FileRequest = tuple[str, Literal["read", "write", "read_write"]]
SessionState = dict[str, bytes]
GapKind = Literal[
    "unsupported_syntax",
    "native_import",
    "native_call",
    "missing_source",
    "dynamic_key",
    "unresolved_call",
    "budget_exceeded",
]
ValueType = Literal[
    "none",
    "bool",
    "integer",
    "int",
    "float",
    "complex",
    "string",
    "str",
    "bytes",
    "bytearray",
    "memoryview",
    "list",
    "tuple",
    "range",
    "slice",
    "dictionary",
    "dict",
    "frozendict",
    "set",
    "frozenset",
    "enumerate",
    "filter",
    "map",
    "reversed",
    "zip",
    "object",
    "type",
    "super",
    "property",
    "classmethod",
    "staticmethod",
    "ellipsis",
    "not_implemented",
    "sentinel",
]


@dataclass(frozen=True)
class ExecutionJob:
    code: str
    language: str
    version: str
    session_id: str
    step_number: int = 1
    id: UUID = field(default_factory=uuid4)


@dataclass(frozen=True)
class AccessPolicy:
    read: tuple[str, ...] = ()
    write: tuple[str, ...] = ()
    files: tuple[FileRequest, ...] = ()


@dataclass(frozen=True)
class Diagnostic:
    message: str
    module: str | None = None
    span: tuple[int, int] | None = None
    call_chain: tuple[str, ...] = ()


@dataclass(frozen=True)
class AnalysisGap:
    kind: GapKind
    diagnostic: Diagnostic


@dataclass(frozen=True)
class Requirement:
    kind: Literal["binding", "value_type", "exportable"]
    target: str
    expected: ValueType | None = None


@dataclass(frozen=True)
class AnalysisResult:
    inputs: tuple[str, ...] = ()
    writes: tuple[str, ...] = ()
    files: tuple[FileRequest, ...] = ()
    runtime_id: str | None = None
    requirements: tuple[Requirement, ...] = ()
    gaps: tuple[AnalysisGap, ...] = ()
    diagnostics: tuple[Diagnostic, ...] = ()

    @property
    def is_complete(self) -> bool:
        return not self.gaps


@dataclass
class SessionContext:
    state: SessionState = field(default_factory=dict)
    permissions: AccessPolicy = field(default_factory=AccessPolicy)


@dataclass(frozen=True)
class ExecutionPlan:
    projection: SessionState
    policy: AccessPolicy


@dataclass
class ExecutionResult:
    stdout: str = ""
    stderr: str = ""
    exit_code: int = 0
    projection: SessionState = field(default_factory=dict)
    retained_keys: dict[str, int] = field(default_factory=dict)


def execute(
    job: ExecutionJob,
    executor: Callable[[ExecutionJob, ExecutionPlan], ExecutionResult],
    *,
    session: SessionContext | None = None,
    analysis: AnalysisResult | None = None,
) -> ExecutionResult:
    context = session if session is not None else SessionContext()
    result: ExecutionResult

    def run(projection, read, write, files):
        nonlocal result
        policy = AccessPolicy(tuple(read), tuple(write), tuple(files))
        result = executor(job, ExecutionPlan(projection, policy))
        if not isinstance(result, ExecutionResult):
            raise TypeError("executor must return ExecutionResult")
        return result

    report = analysis if analysis is not None else AnalysisResult()
    saved = _native.execute(job, run, context, report)
    if saved is not None:
        context.state = saved
    return result
