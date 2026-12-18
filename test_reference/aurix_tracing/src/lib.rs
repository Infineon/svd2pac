/*
Test license

*/
#![cfg_attr(not(feature = "tracing"), no_std)]
#![allow(non_camel_case_types)]
#![doc = "SVD Test for Rust PAC generator"]
#[doc(hidden)]
pub mod common;
#[doc(hidden)]
pub use crate::common::{
    AsPtr as _, Modify as _, NoBitfieldReg as _, Read as _, Reg as _, RegisterValue as _,
    ResetValue as _, Write as _,
};


#[cfg(feature = "tracing")]
pub mod reg_name;
#[cfg(feature = "tracing")]
pub mod tracing;
 
 #[cfg(feature = "timer")]
pub mod timer;
 #[cfg(feature = "uart")]
pub mod uart;
 #[cfg(feature = "foo")]
pub mod foo;
 #[cfg(feature = "escapetest")]
pub mod escapetest;
 #[cfg(feature = "derivedtest")]
pub mod derivedtest;
 #[cfg(feature = "p33")]
pub mod p33;
  #[cfg(feature = "hasheaderstruct")]
pub mod headerstruct;
 #[cfg(feature = "hdrstrder")]
pub mod hdrstructderivedp33;
 #[cfg(feature = "hdrstrderhdrstruct")]
pub mod hdrstructderivedhdr;
 #[cfg(feature = "dimindexperi")]
pub mod dimindexperi;


#[cfg(feature = "csfr_cpu0")]
pub mod csfr_cpu0;
#[cfg(feature = "csfr_cpu1")]
pub mod csfr_cpu1;



#[cfg(feature = "timer")]
#[doc = "Description of peripheral"]
#[non_exhaustive]
pub struct Timer {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "timer")]
unsafe impl ::core::marker::Sync for Timer {}
#[cfg(feature = "timer")]
pub const TIMER: &self::Timer = unsafe { self::Timer::_svd2pac_from_ptr(0x40010000u32 as _) };

#[cfg(feature = "uart")]
#[doc = "Test cluster"]
#[non_exhaustive]
pub struct Uart {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "uart")]
unsafe impl ::core::marker::Sync for Uart {}
#[cfg(feature = "uart")]
pub const UART:[&self::Uart;3] = [  unsafe { self::Uart::_svd2pac_from_ptr(0x50000000u32 as _) },   unsafe { self::Uart::_svd2pac_from_ptr(0x50001004u32 as _) },   unsafe { self::Uart::_svd2pac_from_ptr(0x50002008u32 as _) }, ];
#[cfg(feature = "foo")]
#[doc = "Fake peripheral containing registers with names starting with non XID_Start characters that cannot be directly used as Rust identifier names."]
#[non_exhaustive]
pub struct Foo {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "foo")]
unsafe impl ::core::marker::Sync for Foo {}
#[cfg(feature = "foo")]
pub const FOO: &self::Foo = unsafe { self::Foo::_svd2pac_from_ptr(0x60000000u32 as _) };

#[cfg(feature = "escapetest")]
#[doc = "Fake peripheral containing register with characters that may need to be escaped (and some UTF-8) when documentation is inserted."]
#[non_exhaustive]
pub struct EscapeTest {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "escapetest")]
unsafe impl ::core::marker::Sync for EscapeTest {}
#[cfg(feature = "escapetest")]
pub const ESCAPETEST: &self::EscapeTest = unsafe { self::EscapeTest::_svd2pac_from_ptr(0x70000000u32 as _) };

#[cfg(feature = "derivedtest")]
#[doc = "Fake Peripheral to test cluster and register with derivedFrom attribute"]
#[non_exhaustive]
pub struct DerivedTest {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "derivedtest")]
unsafe impl ::core::marker::Sync for DerivedTest {}
#[cfg(feature = "derivedtest")]
pub const DERIVEDTEST: &self::DerivedTest = unsafe { self::DerivedTest::_svd2pac_from_ptr(0xa0000u32 as _) };

#[cfg(feature = "p33")]
#[doc = "Port naming peripheral struct and peripheral const are the same"]
#[non_exhaustive]
pub struct P33 {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "p33")]
unsafe impl ::core::marker::Sync for P33 {}
#[cfg(feature = "p33")]
pub const P33: &self::P33 = unsafe { self::P33::_svd2pac_from_ptr(0x70100000u32 as _) };

#[cfg(feature = "derivedperipheral")]
pub const DERIVEDPERIPHERAL: &self::P33 = unsafe { self::P33::_svd2pac_from_ptr(0x70200000u32 as _) };

#[cfg(feature = "hasheaderstruct")]
#[doc = "Peripheral with a headerStructName"]
#[non_exhaustive]
pub struct HeaderStruct {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "hasheaderstruct")]
unsafe impl ::core::marker::Sync for HeaderStruct {}
#[cfg(feature = "hasheaderstruct")]
pub const HASHEADERSTRUCT: &self::HeaderStruct = unsafe { self::HeaderStruct::_svd2pac_from_ptr(0x70300000u32 as _) };

#[cfg(feature = "hdrstrder")]
#[doc = "Peripheral with a headerStructName and derived from another peripheral"]
#[non_exhaustive]
pub struct HdrStructDerivedP33 {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "hdrstrder")]
unsafe impl ::core::marker::Sync for HdrStructDerivedP33 {}
#[cfg(feature = "hdrstrder")]
pub const HDRSTRDER: &self::HdrStructDerivedP33 = unsafe { self::HdrStructDerivedP33::_svd2pac_from_ptr(0x70400000u32 as _) };

#[cfg(feature = "hdrstrderhdrstruct")]
#[doc = "Peripheral with a headerStructName and derived from peripheral with headerStructName"]
#[non_exhaustive]
pub struct HdrStructDerivedHdr {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "hdrstrderhdrstruct")]
unsafe impl ::core::marker::Sync for HdrStructDerivedHdr {}
#[cfg(feature = "hdrstrderhdrstruct")]
pub const HDRSTRDERHDRSTRUCT: &self::HdrStructDerivedHdr = unsafe { self::HdrStructDerivedHdr::_svd2pac_from_ptr(0x70500000u32 as _) };

#[cfg(feature = "dimindexperi")]
#[doc = "Test Dim Index"]
#[non_exhaustive]
pub struct DimIndexPeri {
    _marker: ::core::cell::UnsafeCell<()>,
}
#[cfg(feature = "dimindexperi")]
unsafe impl ::core::marker::Sync for DimIndexPeri {}
#[cfg(feature = "dimindexperi")]
pub const DIMINDEXPERI: &self::DimIndexPeri = unsafe { self::DimIndexPeri::_svd2pac_from_ptr(0x70700000u32 as _) };


#[cfg(feature = "csfr_cpu0")]
#[derive(Copy, Clone, Eq, PartialEq)] 
pub struct CsfrCpu0{ptr:*mut u8}
#[cfg(feature = "csfr_cpu0")]
pub const CSFR_CPU0: self::CsfrCpu0 = self::CsfrCpu0{ptr:0x0u32 as _};
#[cfg(feature = "csfr_cpu1")]
#[derive(Copy, Clone, Eq, PartialEq)] 
pub struct CsfrCpu1{ptr:*mut u8}
#[cfg(feature = "csfr_cpu1")]
pub const CSFR_CPU1: self::CsfrCpu1 = self::CsfrCpu1{ptr:0x0u32 as _};

