/*
Test license

*/

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common;
#[allow(unused_imports)]
use crate::common::{
    AsPtr as _, NoBitfieldReg as _, Read as _, Reg as _, RegisterValue as _, ResetValue as _,
    Write as _,
};
#[doc = r"Fake peripheral containing register with characters that may need to be escaped (and some UTF-8) when documentation is inserted."]
impl super::EscapeTest {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "\\[\\]\\\"😀\"\\n\\a\\r\'𒀀𒀽"]
    #[inline(always)]
    pub fn register(&self) -> &'static self::RegisterT {
        unsafe { self::RegisterT::from_ptr(self._svd2pac_as_ptr().wrapping_add(0usize)) }
    }
}

unsafe impl crate::common::AsPtr for super::EscapeTest {
    #[inline(always)]
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

#[doc = "\\[\\]\\\"😀\"\\n\\a\\r\'𒀀𒀽"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Register {
    pub(crate) data: u8,
    pub(crate) mask: u8,
}

impl crate::common::RegisterValue for Register {
    type DataType = u8;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct RegisterT {
    _marker: ::core::cell::UnsafeCell<()>,
}
unsafe impl ::core::marker::Sync for RegisterT {}
unsafe impl crate::common::AsPtr for RegisterT {}
impl crate::common::Reg<Register> for RegisterT {}

unsafe impl crate::common::Read<Register> for RegisterT {}
unsafe impl crate::common::Write<Register> for RegisterT {}
impl Register {
    #[doc = "\\[\\]\\\"😀\"\\n\\a\\r\'𒀀𒀽\n\n### Read/Write\n- **enum_value**: \\[\\]\\\"😀\"\\n\\a\\r\'𒀀𒀽: false"]
    #[inline(always)]
    pub fn field(self) -> crate::common::RegisterFieldBool<1, 1, 0, Register, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Register, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Register> for RegisterT {
    #[inline(always)]
    fn reset_value(&self) -> Register {
        Register::new(0)
    }
}
