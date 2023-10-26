use crate::pxr;
use cpp::cpp;

impl pxr::UsdPrimRange {
    pub fn iter(&self) -> UsdPrimRangeIterator {
        let begin = unsafe {
            cpp!([self as "pxrInternal_v0_22__pxrReserved__::UsdPrimRange *"] -> pxr::UsdPrimRange_iterator as "pxrInternal_v0_22__pxrReserved__::UsdPrimRange::iterator" {
                return self->begin();
            })
        };
        let end = unsafe {
            cpp!([self as "pxrInternal_v0_22__pxrReserved__::UsdPrimRange *"] -> pxr::UsdPrimRange_iterator as "pxrInternal_v0_22__pxrReserved__::UsdPrimRange::iterator" {
                return self->end();
            })
        };

        UsdPrimRangeIterator::new(begin, end)
    }
}

impl pxr::UsdPrimRange_iterator {
    pub fn _increment(&mut self) {
        unsafe {
            cpp!([self as "pxrInternal_v0_22__pxrReserved__::UsdPrimRange::iterator *"] {
                ++(*self);
            });
        }
    }

    pub fn _dereference(&self) -> pxr::UsdPrim {
        unsafe {
            cpp!([self as "const pxrInternal_v0_22__pxrReserved__::UsdPrimRange::iterator *"]
                -> pxr::UsdPrim as "pxrInternal_v0_22__pxrReserved__::UsdPrim" {
                return *(*self);
            })
        }
    }

    pub fn eq(&self, rhs: &Self) -> bool {
        unsafe {
            cpp!([self as "const pxrInternal_v0_22__pxrReserved__::UsdPrimRange::iterator *",
                  rhs as "const pxrInternal_v0_22__pxrReserved__::UsdPrimRange::iterator *"]
                -> bool as "bool" {
                return (*self) == (*rhs);
            })
        }
    }
}

pub struct UsdPrimRangeIterator {
    pub(crate) it: pxr::UsdPrimRange_iterator,
    pub(crate) end: pxr::UsdPrimRange_iterator,
}

impl UsdPrimRangeIterator {
    pub(crate) fn new(begin: pxr::UsdPrimRange_iterator, end: pxr::UsdPrimRange_iterator) -> Self {
        Self { it: begin, end }
    }
}

impl std::iter::Iterator for UsdPrimRangeIterator {
    type Item = pxr::UsdPrim;
    fn next(&mut self) -> Option<Self::Item> {
        if self.it.eq(&self.end) {
            None
        } else {
            let result = self.it._dereference();
            self.it._increment();
            Some(result)
        }
    }
}
