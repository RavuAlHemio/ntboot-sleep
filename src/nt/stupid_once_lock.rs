use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::SeqCst;


pub struct StupidOnceLock<T> {
    is_initializing: AtomicBool,
    is_initialized: AtomicBool,
    data: UnsafeCell<MaybeUninit<T>>,
}
impl<T> StupidOnceLock<T> {
    pub const fn new() -> Self {
        Self {
            is_initializing: AtomicBool::new(false),
            is_initialized: AtomicBool::new(false),
            data: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    pub fn get(&self) -> Option<&T> {
        if self.is_initialized.load(SeqCst) {
            // SAFETY: STATE_INITIALIZED means self.data contains a valid, initialized value
            let data_mu = unsafe { self.data.as_ref_unchecked() };
            let data_t = unsafe { data_mu.assume_init_ref() };
            Some(data_t)
        } else {
            None
        }
    }

    pub fn set(&self, value: T) -> Result<(), T> {
        // raise the is_initializing flag
        let is_already_initializing = self.is_initializing.swap(true, SeqCst);
        if is_already_initializing {
            // nope, somebody else is already working on that
            return Err(value);
        }

        // check the is_initialized flag
        if self.is_initialized.load(SeqCst) {
            // yup; lower the is_initializing flag and get out
            self.is_initializing.store(false, SeqCst);
            return Err(value);
        }

        // set the value
        let data_mu = unsafe { self.data.as_mut_unchecked() };
        *data_mu = MaybeUninit::new(value);

        // mark as initialized and as no longer initializing
        self.is_initialized.store(true, SeqCst);
        self.is_initializing.store(false, SeqCst);
        Ok(())
    }
}
impl<T> Drop for StupidOnceLock<T> {
    #[inline]
    fn drop(&mut self) {
        if self.is_initialized.swap(false, SeqCst) {
            // we have a value to clean up
            let data_mu = unsafe { self.data.as_mut_unchecked() };
            unsafe { data_mu.assume_init_drop() };
        }
    }
}
unsafe impl<T: Send> Send for StupidOnceLock<T> {}
unsafe impl<T: Send> Sync for StupidOnceLock<T> {}
