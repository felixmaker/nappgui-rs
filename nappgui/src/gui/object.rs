use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

/// Trait for objects easy conversion.
pub trait AsObject<T>
where
    T: Copy,
{
    /// Convert the object to the specified type.
    fn as_object(self) -> T;
}

impl<T> AsObject<T> for T
where
    T: Copy,
{
    fn as_object(self) -> T {
        self
    }
}

pub(crate) struct ObjectInner<T, P> {
    pub(crate) ptr: Cell<*mut T>,
    pub(crate) props: P,
}

/// Macro to implement the `Object` trait for widget types.
macro_rules! define_object {
    ($type:ident, $inner_type:ident, $nappgui_type:ident, $props:ident) => {
        pub(crate) type $inner_type = crate::gui::ObjectInner<nappgui_sys::$nappgui_type, $props>;

        #[doc = concat!("The ", stringify!($type), " object.")]
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $type(
            pub(crate) crate::gui::GUID,
            pub(crate) std::marker::PhantomData<std::rc::Rc<()>>,
        );

        impl $type {
            pub(crate) fn from_raw(ptr: *mut nappgui_sys::$nappgui_type) -> Self {
                assert!(
                    !ptr.is_null(),
                    concat!(
                        "Try to wrap a null pointer to ",
                        stringify!($type),
                        " object."
                    )
                );
                let id = ptr as usize;
                if crate::gui::global_object::<$inner_type, _, _>(id, |_| ()).is_some() {
                    return Self(id, std::marker::PhantomData);
                }
                let inner = crate::gui::ObjectInner {
                    ptr: std::cell::Cell::new(ptr),
                    props: $props::default(),
                };
                let id = ptr as _;
                let id = crate::gui::global_object_insert(id, inner);
                Self(id, std::marker::PhantomData)
            }

            pub(crate) fn inner<F, R>(&self, f: F) -> Option<R>
            where
                F: FnOnce(&$inner_type) -> R,
            {
                crate::gui::global_object(self.0, f)
            }

            /// Returns a pointer to the object. Can be null.
            pub(crate) fn as_ptr(&self) -> *mut nappgui_sys::$nappgui_type {
                self.inner(|inner| inner.ptr.get())
                    .unwrap_or(std::ptr::null_mut())
            }
        }
    };
}

/// Callback type for event handlers.
pub type Callback<T, R = ()> = RefCell<Option<Rc<dyn Fn(&T) -> R + 'static>>>;
/// Void callback type for event handlers.
pub type VoidCallback<R = ()> = RefCell<Option<Rc<dyn Fn() -> R + 'static>>>;

pub(crate) type GUID = usize;

thread_local! {
    pub(crate)  static GLOBAL_OBJECTS: RefCell<HashMap<GUID, Rc<dyn Any + 'static>>> = Default::default();
}

pub(crate) fn global_object_insert<T>(object_id: GUID, object: T) -> GUID
where
    T: Any + 'static,
{
    let object = Rc::new(object);
    GLOBAL_OBJECTS.with_borrow_mut(|objects| objects.insert(object_id, object));
    object_id
}

pub(crate) fn global_object<T, F, R>(uid: GUID, f: F) -> Option<R>
where
    T: Any + 'static,
    F: FnOnce(&T) -> R,
{
    let object = GLOBAL_OBJECTS.with_borrow(|objects| objects.get(&uid).map(|x| x.clone()))?;
    if let Ok(object) = object.downcast::<T>() {
        Some(f(object.as_ref()))
    } else {
        None
    }
}

pub(crate) fn global_object_remove(uid: GUID) {
    GLOBAL_OBJECTS.with_borrow_mut(|objects| objects.remove(&uid));
}

macro_rules! listener {
    ($ptr: expr, $type:ident, $member:ident($($params: ty)?) $(-> $return:ty)?) => {{
        #[allow(unused)]
        extern "C" fn shim(obj: *mut std::ffi::c_void, event: *mut nappgui_sys::Event) {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let Some(Some(f)) =
                    crate::gui::global_object(obj as _, |x: &$type| x.props.$member.borrow().clone())
                else {
                    return;
                };
                let event = crate::core::event::Event::new(event);
                $(
                    let params = unsafe { event.params::<$params>() };
                )?
                let r = f($(&(params as $params))?);
                $( unsafe { event.result(r as $return); })?
            }));
        }

        let listener = unsafe { nappgui_sys::listener_imp($ptr as _, Some(shim)) };
        listener
    }};
}

pub(crate) use define_object;
pub(crate) use listener;
