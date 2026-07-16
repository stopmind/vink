use std::mem::forget;

pub struct Defer<T: FnMut()>(pub T);

impl<T: FnMut()> Defer<T> {
    pub fn cancel(self) {
        forget(self);
    }
}

impl<T: FnMut()> Drop for Defer<T> {
    fn drop(&mut self) {
        self.0()
    }
}