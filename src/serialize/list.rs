// SPDX-License-Identifier: (Apache-2.0 OR MIT)

use crate::exc::OBJECT_MODIFIED_DURING_ITERATION;
use crate::ffi::{pylist_get_item, BorrowedWithType};
use crate::serialize::{Error, Serialize, Serializer};
use pyo3::prelude::*;
use pyo3::sync::critical_section::with_critical_section;
use pyo3::types::PyList;

#[repr(transparent)]
pub struct List<'a, 'py> {
    obj: Borrowed<'a, 'py, PyList>,
}

impl<'a, 'py> List<'a, 'py> {
    #[inline]
    pub fn try_new_exact(obj: BorrowedWithType<'a, 'py>) -> Option<Self> {
        Some(Self {
            obj: obj.cast_exact::<PyList>()?,
        })
    }

    #[inline]
    pub fn try_new(obj: BorrowedWithType<'a, 'py>) -> Option<Self> {
        Some(Self {
            obj: obj.cast::<PyList>()?,
        })
    }
}

impl Serialize for List<'_, '_> {
    fn serialize(&self, serializer: &mut Serializer<'_, '_>) -> Result<(), Error> {
        with_critical_section(&self.obj, || {
            let len = self.obj.len();
            serializer.serialize_seq(len, |seq| {
                for i in 0..len {
                    let Some(item) = pylist_get_item(self.obj, i) else {
                        return Err(Error::custom(OBJECT_MODIFIED_DURING_ITERATION));
                    };
                    seq.serialize_element(&item.as_borrowed())?;
                }
                Ok(())
            })
        })
    }
}
