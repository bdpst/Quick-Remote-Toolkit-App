use crate::models::Event;
use std::{
    panic::{UnwindSafe, catch_unwind},
    sync::{Arc, mpsc::Sender},
    thread::{self, JoinHandle},
};

pub fn start<T>(
    tx: &Sender<Event>,
    work: impl FnOnce() -> Result<T, String> + Send + UnwindSafe + 'static,
    finish: impl Fn(Result<T, String>) -> Event + Send + Sync + 'static,
) -> Option<JoinHandle<()>>
where
    T: 'static,
{
    let worker_tx = tx.clone();
    let finish = Arc::new(finish);
    let worker_finish = finish.clone();
    match thread::Builder::new().spawn(move || {
        let result = catch_unwind(work)
            .unwrap_or_else(|_| Err("Фоновая операция аварийно завершилась.".into()));
        let _ = worker_tx.send(worker_finish(result));
    }) {
        Ok(worker) => Some(worker),
        Err(error) => {
            let _ = tx.send(finish(Err(format!("Не удалось запустить задачу: {error}"))));
            None
        }
    }
}
