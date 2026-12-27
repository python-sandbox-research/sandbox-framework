import unittest
from typing import get_args

from sandbox_framework import (
    AccessPolicy,
    AnalysisGap,
    AnalysisResult,
    Diagnostic,
    ExecutionJob,
    ExecutionResult,
    IncompleteAnalysisError,
    Requirement,
    SessionContext,
    ValueType,
    execute,
)


class ExecutionTests(unittest.TestCase):
    def setUp(self):
        self.job = ExecutionJob("total = price * 2", "python", "3.13", "orders")
        self.session = SessionContext(
            state={"price": b"21", "secret": b"hidden"},
            permissions=AccessPolicy(
                read=("price",), write=("total",), files=(("items", "read"),)
            ),
        )
        self.analysis = AnalysisResult(
            inputs=("price", "secret"),
            writes=("total", "secret"),
            files=(("items", "read"), ("items", "write")),
        )

    def run_job(self, executor):
        return execute(self.job, executor, session=self.session, analysis=self.analysis)

    def test_executor_receives_filtered_plan_and_saves_changes(self):
        def executor(job, plan):
            self.assertEqual(job, self.job)
            self.assertEqual(plan.projection, {"price": b"21"})
            self.assertEqual(plan.policy, self.session.permissions)
            return ExecutionResult(stdout="42\n", projection={"total": b"42"})

        self.assertEqual(self.run_job(executor).stdout, "42\n")
        self.assertEqual(self.session.state["total"], b"42")
        self.assertEqual(self.session.state["secret"], b"hidden")

    def test_incomplete_report_stops_before_execution(self):
        before = self.session.state.copy()
        reason = Diagnostic("opaque call", "orders", (8, 13), ("cost",))
        self.analysis = AnalysisResult(
            inputs=("price",),
            writes=("total",),
            gaps=(AnalysisGap("native_call", reason),),
        )
        self.assertFalse(self.analysis.is_complete)
        with self.assertRaisesRegex(IncompleteAnalysisError, "opaque call"):
            self.run_job(lambda job, plan: self.fail("unexpected execution"))
        self.assertEqual(self.session.state, before)

    def test_diagnostics_do_not_block_a_satisfied_requirement(self):
        self.analysis = AnalysisResult(
            inputs=("price",),
            requirements=(Requirement("binding", "price"),),
            diagnostics=(Diagnostic("price read", span=(8, 13)),),
        )
        self.assertTrue(self.analysis.is_complete)
        self.assertEqual(self.run_job(lambda job, plan: ExecutionResult()).exit_code, 0)

    def test_unverified_preconditions_stop_before_execution(self):
        reports = [
            AnalysisResult(runtime_id="unknown-build"),
            AnalysisResult(requirements=(Requirement("binding", "missing"),)),
            AnalysisResult(requirements=(Requirement("exportable", "total"),)),
        ]
        for report in reports:
            with self.subTest(report=report), self.assertRaises(PermissionError):
                self.analysis = report
                self.run_job(lambda job, plan: self.fail("unexpected execution"))

    def test_declared_value_types_reach_the_controller(self):
        for name in get_args(ValueType):
            with self.subTest(name=name):
                self.analysis = AnalysisResult(
                    requirements=(Requirement("value_type", "price", name),)
                )
                with self.assertRaisesRegex(PermissionError, "Cannot verify type"):
                    self.run_job(lambda job, plan: self.fail("unexpected execution"))

    def test_invalid_analysis_metadata_is_rejected(self):
        reports = [
            AnalysisResult(gaps=(AnalysisGap("unknown", Diagnostic("bad gap")),)),
            AnalysisResult(requirements=(Requirement("unknown", "price"),)),
            AnalysisResult(requirements=(Requirement("binding", "price", "bool"),)),
            AnalysisResult(requirements=(Requirement("value_type", "price", "bad"),)),
            AnalysisResult(diagnostics=(Diagnostic("invalid range", span=(5, 2)),)),
        ]
        for report in reports:
            with self.subTest(report=report), self.assertRaises(ValueError):
                self.analysis = report
                self.run_job(lambda job, plan: self.fail("unexpected execution"))

    def test_unauthorized_write_rejects_all_changes(self):
        result = ExecutionResult(projection={"total": b"0", "secret": b"changed"})
        with self.assertRaises(PermissionError):
            self.run_job(lambda job, plan: result)
        self.assertNotIn("total", self.session.state)
        self.assertEqual(self.session.state["secret"], b"hidden")

    def test_failure_does_not_save_state(self):
        for exit_code in (7, 124, 125):
            with self.subTest(exit_code=exit_code):
                failed = ExecutionResult(
                    exit_code=exit_code, stderr="error", projection={"total": b"0"}
                )
                self.assertEqual(self.run_job(lambda job, plan: failed), failed)
                self.assertNotIn("total", self.session.state)

    def test_python_exception_propagates(self):
        def executor(job, plan):
            raise TimeoutError("executor timeout")

        with self.assertRaisesRegex(TimeoutError, "executor timeout"):
            self.run_job(executor)

    def test_invalid_return_type_is_rejected(self):
        with self.assertRaisesRegex(TypeError, "ExecutionResult"):
            execute(self.job, lambda job, plan: 42)

    def test_invalid_file_mode_is_rejected_before_execution(self):
        self.analysis = AnalysisResult(files=(("items", "invalid"),))
        with self.assertRaisesRegex(ValueError, "Invalid file mode"):
            self.run_job(lambda job, plan: self.fail("unexpected execution"))
