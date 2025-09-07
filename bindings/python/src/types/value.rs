use pyo3::{
    prelude::*,
    types::{PyBool, PyFloat, PyInt, PyString},
};

#[derive(Debug)]
pub(crate) struct Value {
    pub(crate) inner: base_openmetadataresolver::Value,
}

impl<'py> FromPyObject<'py> for Value {
    fn extract_bound(obj: &Bound<'py, PyAny>) -> PyResult<Self> {
        if obj.is_none() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::None,
            })
        } else if obj.is_instance_of::<PyBool>() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::Bool(obj.extract::<bool>()?),
            })
        } else if obj.is_instance_of::<PyInt>() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::Integer(obj.extract::<i64>()?),
            })
        } else if obj.is_instance_of::<PyFloat>() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::Float(obj.extract::<f64>()?),
            })
        } else if obj.is_instance_of::<PyString>() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::String(obj.extract::<String>()?),
            })
        } else if let Ok(value) = obj.extract::<std::collections::HashMap<String, Value>>() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::Map(
                    value.into_iter().map(|(k, v)| (k, v.inner)).collect(),
                ),
            })
        } else if let Ok(value) = obj.extract::<Vec<Value>>() {
            Ok(Self {
                inner: base_openmetadataresolver::Value::Array(
                    value.into_iter().map(|v| v.inner).collect(),
                ),
            })
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyTypeError, _>(format!(
                "Cannot convert {} to Value",
                obj.get_type().name()?
            )))
        }
    }
}

impl<'py> IntoPyObject<'py> for Value {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>; // in most cases this will be `Bound`
    type Error = PyErr; // the conversion error type, has to be convertible to `PyErr`

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        match self.inner {
            base_openmetadataresolver::Value::None => {
                py.None().into_pyobject(py).map_err(|err| err.into())
            }
            base_openmetadataresolver::Value::Bool(value) => value
                .into_pyobject(py)
                .map(|v| v.as_any().clone())
                .map_err(|err| err.into()),
            base_openmetadataresolver::Value::Integer(value) => value
                .into_pyobject(py)
                .map(|v| v.into_any())
                .map_err(|err| err.into()),
            base_openmetadataresolver::Value::Float(value) => value
                .into_pyobject(py)
                .map(|v| v.into_any())
                .map_err(|err| err.into()),
            base_openmetadataresolver::Value::String(value) => value
                .into_pyobject(py)
                .map(|v| v.into_any())
                .map_err(|err| err.into()),
            base_openmetadataresolver::Value::Array(value) => value
                .into_iter()
                .map(|v| Value { inner: v })
                .collect::<Vec<Value>>()
                .into_pyobject(py),
            base_openmetadataresolver::Value::Map(value) => value
                .into_iter()
                .map(|(k, v)| (k, Value { inner: v }))
                .collect::<std::collections::HashMap<String, Value>>()
                .into_pyobject(py)
                .map(|v| v.into_any()),
        }
    }
}
