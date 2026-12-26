use crate::session::{files, variables};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use sandbox_framework::analysis::analysis_gap::{AnalysisGap, GapKind};
use sandbox_framework::analysis::analysis_result::AnalysisResult;
use sandbox_framework::analysis::diagnostic::Diagnostic;
use sandbox_framework::analysis::requirement::{Requirement, ValueType};
use sandbox_framework::session::data_access::DataAccess;

#[derive(FromPyObject)]
pub struct Analysis {
    inputs: Vec<String>,
    writes: Vec<String>,
    files: Vec<(String, String)>,
    runtime_id: Option<String>,
    requirements: Vec<PyRequirement>,
    gaps: Vec<PyGap>,
    diagnostics: Vec<PyDiagnostic>,
}

#[derive(FromPyObject)]
struct PyRequirement {
    kind: String,
    target: String,
    expected: Option<String>,
}

#[derive(FromPyObject)]
struct PyGap {
    kind: String,
    diagnostic: PyDiagnostic,
}

#[derive(FromPyObject)]
struct PyDiagnostic {
    message: String,
    module: Option<String>,
    span: Option<(usize, usize)>,
    call_chain: Vec<String>,
}

impl Analysis {
    pub fn into_report(self) -> PyResult<AnalysisResult> {
        Ok(AnalysisResult {
            inputs: variables(self.inputs),
            writes: variables(self.writes),
            files: files(self.files)?,
            runtime_id: self.runtime_id,
            requirements: self
                .requirements
                .into_iter()
                .map(requirement)
                .collect::<PyResult<_>>()?,
            gaps: self.gaps.into_iter().map(gap).collect::<PyResult<_>>()?,
            diagnostics: self
                .diagnostics
                .into_iter()
                .map(diagnostic)
                .collect::<PyResult<_>>()?,
        })
    }
}

fn requirement(item: PyRequirement) -> PyResult<Requirement> {
    match (item.kind.as_str(), item.expected.as_deref()) {
        ("binding", None) => Ok(Requirement::Binding(item.target)),
        ("exportable", None) => Ok(Requirement::Exportable(item.target)),
        ("value_type", Some(name)) => {
            let expected = match name {
                "none" => ValueType::None,
                "bool" => ValueType::Bool,
                "integer" => ValueType::Integer,
                "float" => ValueType::Float,
                "string" => ValueType::String,
                "bytes" => ValueType::Bytes,
                "dictionary" => ValueType::Dictionary,
                _ => return Err(PyValueError::new_err(format!("Invalid value type {name}"))),
            };
            Ok(Requirement::ValueType {
                target: DataAccess::Variable(item.target),
                expected,
            })
        }
        (kind, expected) => Err(PyValueError::new_err(format!(
            "Invalid requirement {kind} with expected type {expected:?}"
        ))),
    }
}

fn gap(item: PyGap) -> PyResult<AnalysisGap> {
    let kind = match item.kind.as_str() {
        "unsupported_syntax" => GapKind::UnsupportedSyntax,
        "native_import" => GapKind::NativeImport,
        "native_call" => GapKind::NativeCall,
        "missing_source" => GapKind::MissingSource,
        "dynamic_key" => GapKind::DynamicKey,
        "unresolved_call" => GapKind::UnresolvedCall,
        "budget_exceeded" => GapKind::BudgetExceeded,
        name => {
            return Err(PyValueError::new_err(format!(
                "Invalid analysis gap {name}"
            )));
        }
    };
    Ok(AnalysisGap {
        kind,
        diagnostic: diagnostic(item.diagnostic)?,
    })
}

fn diagnostic(item: PyDiagnostic) -> PyResult<Diagnostic> {
    if item.span.is_some_and(|(start, end)| start > end) {
        return Err(PyValueError::new_err(
            "Diagnostic span ends before it starts",
        ));
    }
    Ok(Diagnostic {
        message: item.message,
        module: item.module,
        span: item.span.map(|(start, end)| start..end),
        call_chain: item.call_chain,
    })
}
