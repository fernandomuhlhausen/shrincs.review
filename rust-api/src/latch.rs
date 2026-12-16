//! An answer that is being made, for the requests that wait for it: in the server as tasks, without a thread and without a
//! connection; elsewhere on their own thread.
use std::{future::Future, pin::pin, sync::Arc, task::{Context, Poll, Wake, Waker}, thread::Thread};
use tokio::sync::Semaphore;

pub struct Latch(Semaphore);
impl Default for Latch {
    fn default() -> Latch {
        Latch(Semaphore::const_new(0))
    }
}

impl Latch {
    /// The answer is there, or will never come.
    pub fn open(&self) {
        self.0.close();
    }
    pub async fn wait(&self) {
        let _ = self.0.acquire().await; // Nobody adds a permit: it ends when the semaphore is closed.
    }
    pub fn block(&self) {
        struct Parked(Thread);
        impl Wake for Parked {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
        }
        let waker = Waker::from(Arc::new(Parked(std::thread::current())));
        let mut wait = pin!(self.wait());
        while let Poll::Pending = wait.as_mut().poll(&mut Context::from_waker(&waker)) {
            std::thread::park();
        }
    }
}
