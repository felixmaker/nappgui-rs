use std::rc::Rc;

use crate::{
    draw_2d::Image,
    gui::{define_object, listener, VoidCallback},
    types::Scale,
};

use nappgui_sys::{
    imageview_OnClick, imageview_OnOverDraw, imageview_create, imageview_get_image,
    imageview_image, imageview_scale, imageview_size, imageview_tooltip,
};

#[derive(Default)]
pub(crate) struct ImageViewProps {
    on_click: VoidCallback<()>,
    on_over_draw: crate::gui::Callback<crate::gui::event::DrawEvent>,
}

define_object!(ImageView, ImageViewInner, ImageView, ImageViewProps);

impl ImageView {
    /// Creates an image view control (`imageview_create`).
    pub fn new() -> Self {
        unsafe { ImageView::from_raw(imageview_create()) }
    }

    /// Sets the default control size (`imageview_size`).
    pub fn set_size(&self, width: f32, height: f32) {
        let size = nappgui_sys::S2Df { width, height };
        unsafe {
            imageview_size(self.as_ptr(), size);
        }
    }

    /// Sets the scaling mode applied to the displayed image (`imageview_scale`).
    pub fn set_scale(&self, scale: Scale) {
        unsafe {
            imageview_scale(self.as_ptr(), scale as _);
        }
    }

    /// Sets the image displayed by the control (`imageview_image`).
    pub fn set_image(&self, image: &Image) {
        unsafe {
            imageview_image(self.as_ptr(), image.as_ptr());
        }
    }

    /// Sets the tooltip shown when hovering over the control (`imageview_tooltip`).
    pub fn set_tooltip(&self, text: &str) {
        let text = std::ffi::CString::new(text).unwrap();
        unsafe {
            imageview_tooltip(self.as_ptr(), text.as_ptr());
        }
    }

    /// Sets the click event handler (`imageview_OnClick`).
    pub fn set_on_click_handler<F>(&self, callback: F)
    where
        F: Fn() + 'static,
    {
        self.inner(|inner| *inner.props.on_click.borrow_mut() = Some(Rc::new(callback)));
        let listener = listener!(self.as_ptr(), ImageViewInner, on_click());
        unsafe { imageview_OnClick(self.as_ptr(), listener) };
    }

    /// Sets a handler to draw an overlay while the pointer hovers over the image (`imageview_OnOverDraw`).
    pub fn set_on_over_draw_handler<F>(&self, callback: F)
    where
        F: Fn(&crate::gui::event::DrawEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_over_draw.borrow_mut() = Some(Rc::new(callback)));
        let listener = listener!(self.as_ptr(), ImageViewInner, on_over_draw(crate::gui::event::DrawEvent));
        unsafe { imageview_OnOverDraw(self.as_ptr(), listener) };
    }

    /// Returns a cloned copy of the currently displayed image, if any (`imageview_get_image`).
    pub fn image(&self) -> Option<Image> {
        let image = unsafe { imageview_get_image(self.as_ptr()) };
        if image.is_null() {
            None
        } else {
            Some(unsafe { Image::from_raw_cloned(image) })
        }
    }
}
