// SPDX-License-Identifier: (Apache-2.0 OR MIT)

use crate::opt::PACKB_OPT_MASK;
use crate::serialize::default::DefaultHook;
use crate::serialize::writer::BytesWriter;
use crate::serialize::Serializer;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// A MessagePack serializer that stores a sequence of serialized objects.
#[pyclass(name = "Packer", module = "ormsgpack")]
pub struct PyPacker {
    writer: Option<BytesWriter>,
}

// The writer is exclusively owned and accessed only by mutable methods while
// attached to Python. PyO3 enforces exclusive borrowing across threads, and Drop
// attaches before releasing any remaining Python allocation.
unsafe impl Send for PyPacker {}
unsafe impl Sync for PyPacker {}

impl Drop for PyPacker {
    fn drop(&mut self) {
        if let Some(writer) = self.writer.take() {
            Python::attach(|_| drop(writer));
        }
    }
}

#[pymethods]
impl PyPacker {
    #[new]
    fn new() -> Self {
        Self { writer: None }
    }

    /// Serialize a Python object, append the result to the sequence
    /// and return its size in bytes. A serialization error empties
    /// the packer.
    #[pyo3(signature = (obj, /, default = None, option = None))]
    fn pack(
        &mut self,
        obj: &Bound<'_, PyAny>,
        default: Option<&Bound<'_, PyAny>>,
        option: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<usize> {
        let py = obj.py();
        let state = crate::STATE.get(py).unwrap();
        let opts = crate::parse_option_arg(option, PACKB_OPT_MASK)
            .map_err(|()| state.serialize.error(py, "Invalid opts"))?;
        if default.is_some_and(|value| !value.is_callable()) {
            return Err(PyTypeError::new_err("default must be a callable"));
        }
        let default_hook = DefaultHook::new(default.map(Bound::as_borrowed));
        let mut writer = self.writer.take().unwrap_or_else(BytesWriter::default);
        let start = writer.len();
        let mut serializer =
            Serializer::new(py, &mut writer, &state.serialize, &default_hook, opts);
        serializer
            .serialize(obj.as_borrowed())
            .map_err(|err| err.into_pyerr(py, &state.serialize))?;
        let size = writer.len() - start;
        self.writer = Some(writer);
        Ok(size)
    }

    /// Return the sequence of serialized objects and empty the packer.
    fn flush<'py>(&mut self, py: Python<'py>) -> Bound<'py, PyBytes> {
        match self.writer.take() {
            Some(writer) => writer.finish(py),
            None => PyBytes::new(py, b""),
        }
    }
}
