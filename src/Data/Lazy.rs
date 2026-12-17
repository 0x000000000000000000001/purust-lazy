use std::rc::Rc;

type PurustLazyCallback = purust_core::Func1<(), crate::UnknownType>;

// This is the foreign Data.Lazy.Lazy payload, not the Control.Lazy dictionary.
// Uses perceus_ptr::LazyThunk (single-allocation inline SBO in single-threaded
// Rc mode, Mutex + Condvar in multi-threaded Arc mode).
pub struct Lazy(purust_core::LazyThunk<crate::UnknownType>);

#[inline]
pub fn Data_Lazy_defer(callback: PurustLazyCallback) -> Rc<Lazy> {
    Rc::new(Lazy(purust_core::LazyThunk::new(move || callback(()))))
}

#[inline]
pub fn Data_Lazy_defer_fn<F: Fn() -> crate::UnknownType + 'static>(callback: F) -> Rc<Lazy> {
    Rc::new(Lazy(purust_core::LazyThunk::new(callback)))
}

#[inline]
pub fn Data_Lazy_force(lazy: Rc<Lazy>) -> crate::UnknownType {
    match Rc::try_unwrap(lazy) {
        Ok(inner) => inner.0.into_value(),
        Err(shared) => shared.0.force(),
    }
}

#[inline]
pub fn Data_Lazy_force_ref(lazy: &Lazy) -> crate::UnknownType {
    lazy.0.force()
}
