"""Check expected reports against CPython on a small, fixed set of examples."""

import unittest

from sandbox_framework import AnalysisResult


class ObservedBindings(dict):
    """Track reads of the initial state and assignments at module scope."""

    def __init__(self, **state):
        super().__init__(state)
        self.inputs = set()
        self.writes = set()

    def __getitem__(self, name):
        if name not in self.writes:
            self.inputs.add(name)
        return super().__getitem__(name)

    def __setitem__(self, name, value):
        self.writes.add(name)
        super().__setitem__(name, value)


class AnalysisContractTests(unittest.TestCase):
    def test_inputs_are_old_values_read_on_at_least_one_path(self):
        cases = [
            ("x = 10", AnalysisResult(writes=("x",))),
            ("x = y", AnalysisResult(inputs=("y",), writes=("x",))),
            ("x = x + 1", AnalysisResult(inputs=("x",), writes=("x",))),
            ("x = 10\ny = x", AnalysisResult(writes=("x", "y"))),
            (
                "if flag:\n    x = 10\ny = x",
                AnalysisResult(inputs=("flag", "x"), writes=("x", "y")),
            ),
            (
                "if flag:\n    x = 10\nelse:\n    x = 20\ny = x",
                AnalysisResult(inputs=("flag",), writes=("x", "y")),
            ),
        ]
        for source, expected in cases:
            with self.subTest(source=source):
                inputs, writes = set(), set()
                for flag in (False, True):
                    bindings = ObservedBindings(x=1, y=2, flag=flag)
                    exec(source, {}, bindings)  # noqa: S102 - fixed test literals only
                    inputs.update(bindings.inputs)
                    writes.update(bindings.writes)
                self.assertCountEqual(expected.inputs, inputs)
                self.assertCountEqual(expected.writes, writes)
