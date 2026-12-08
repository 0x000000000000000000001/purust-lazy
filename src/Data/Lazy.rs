use std::rc::Rc;

type PurustLazyCallback = purust_core::Func1<(), crate::UnknownType>;

// This is the foreign Data.Lazy.Lazy payload, not the Control.Lazy dictionary.
// Uses perceus_ptr::LazyCell (lock-free RefCell in single-threaded Rc mode,
// Mutex + Condvar in --threaded Arc mode).
pub struct Lazy(purust_core::LazyCell<PurustLazyCallback, crate::UnknownType>);

#[inline]
pub fn Data_Lazy_defer(callback: PurustLazyCallback) -> Rc<Lazy> {
    Rc::new(Lazy(purust_core::LazyCell::new(callback)))
}

#[inline]
pub fn Data_Lazy_force(lazy: Rc<Lazy>) -> crate::UnknownType {
    lazy.0.force(|callback| callback(()))
}

#[inline]
pub fn Data_Lazy_force_ref(lazy: &Lazy) -> crate::UnknownType {
    lazy.0.force(|callback| callback(()))
}
