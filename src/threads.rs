// // Define a Worker struct
// #[derive(Clone, Debug)]
// pub struct WorkerThread<S> {
//   // tx: std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>,
//   // tx: crossbeam::channel::Sender<Box<dyn FnOnce() + Send>>,
//   tx: S,
// }

// impl Default for WorkerThread<std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>> {
//   fn default() -> Self { WorkerThread::new() }
// }

// impl Default for WorkerThread<crossbeam::channel::Sender<Box<dyn FnOnce() + Send>>> {
//   fn default() -> Self { WorkerThread::new() }
// }

// impl WorkerThread<std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>> {
//   // Create a new worker thread
//   pub fn new() -> Self {
//     let (tx, rx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();

//     std::thread::spawn(move || {
//       for task in rx {
//         // Execute each task in order
//         task();
//       }
//       println!("Worker thread exiting.");
//     });

//     WorkerThread { tx }
//   }

//   // Send a task to the worker
//   pub fn send(&self, f: impl FnOnce() + Send + 'static) { self.tx.send(Box::new(f)).unwrap(); }
// }

// impl WorkerThread<crossbeam::channel::Sender<Box<dyn FnOnce() + Send>>> {
//   // Create a new worker thread
//   pub fn new() -> Self {
//     // let (tx, rx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
//     let (tx, rx) = crossbeam::channel::unbounded::<Box<dyn FnOnce() + Send>>();

//     std::thread::spawn(move || {
//       for task in rx {
//         // Execute each task in order
//         task();
//       }
//       println!("Worker thread exiting.");
//     });

//     WorkerThread { tx }
//   }

//   // Send a task to the worker
//   pub fn send(&self, f: impl FnOnce() + Send + 'static) { self.tx.send(Box::new(f)).unwrap(); }
// }

// use std::marker::PhantomData;

// // Trait abstracting a channel that can send boxed closures.
// pub trait UniWorkerChannel: Clone {
//   type Item;
//   type Receiver: IntoIterator<Item = Self::Item> + Send + 'static;

//   fn create() -> (Self, Self::Receiver);
//   fn send(&self, item: Self::Item);
// }

// // ----- std::sync::mpsc implementation -----
// impl UniWorkerChannel for std::sync::mpsc::Sender<Box<dyn FnOnce() + Send + Sync>> {
//   type Item = Box<dyn FnOnce() + Send + Sync>;
//   type Receiver = std::sync::mpsc::Receiver<Box<dyn FnOnce() + Send + Sync>>;

//   fn create() -> (Self, Self::Receiver) { std::sync::mpsc::channel() }

//   fn send(&self, item: Self::Item) { std::sync::mpsc::Sender::send(self, item).unwrap(); }
// }

// // ----- crossbeam::channel implementation -----
// impl UniWorkerChannel for crossbeam::channel::Sender<Box<dyn FnOnce() + Send + Sync>> {
//   type Item = Box<dyn FnOnce() + Send + Sync>;
//   type Receiver = crossbeam::channel::Receiver<Box<dyn FnOnce() + Send + Sync>>;

//   fn create() -> (Self, Self::Receiver) { crossbeam::channel::unbounded() }

//   fn send(&self, item: Self::Item) { crossbeam::channel::Sender::send(self, item).unwrap(); }
// }

// Trait abstracting a channel that can send boxed closures.
pub trait UniChannel<T>: Clone {
  type Receiver: IntoIterator<Item = T> + Send + 'static;

  fn create() -> (Self, Self::Receiver);
  fn send(&self, item: T);
}

// ----- std::sync::mpsc implementation -----
impl<T: Send + 'static> UniChannel<T> for std::sync::mpsc::Sender<T> {
  type Receiver = std::sync::mpsc::Receiver<T>;

  fn create() -> (Self, Self::Receiver) { std::sync::mpsc::channel() }

  fn send(&self, item: T) { std::sync::mpsc::Sender::send(self, item).unwrap(); }
}

// ----- crossbeam::channel implementation -----
impl<T: Send + 'static> UniChannel<T> for crossbeam::channel::Sender<T> {
  type Receiver = crossbeam::channel::Receiver<T>;

  fn create() -> (Self, Self::Receiver) { crossbeam::channel::unbounded() }

  fn send(&self, item: T) { crossbeam::channel::Sender::send(self, item).unwrap(); }
}

// // ----- WorkerThread (generic over any Channel sender) -----
// #[derive(Clone, Debug)]
// pub struct WorkerThread<S> {
//   tx: S,
// }

// impl<S> WorkerThread<S>
// where
//   S: UniWorkerChannel<Item = Box<dyn FnOnce() + Send + Sync>>,
// {
//   pub fn new() -> Self {
//     let (tx, rx) = S::create();

//     std::thread::spawn(move || {
//       for task in rx {
//         task();
//       }
//       println!("Worker thread exiting.");
//     });

//     WorkerThread { tx }
//   }

//   pub fn send(&self, f: impl FnOnce() + Send + Sync + 'static) { self.tx.send(Box::new(f)); }
// }

// // Blanket Default implementation – no per‑type boilerplate
// impl<S> Default for WorkerThread<S>
// where
//   S: UniWorkerChannel<Item = Box<dyn FnOnce() + Send + Sync>>,
// {
//   fn default() -> Self { Self::new() }
// }

// #[derive(Clone, Debug)]
// pub struct ChannelMessage<T> {
//   pub ch: (crossbeam::channel::Sender<T>, crossbeam::channel::Receiver<T>),
// }

// impl<T> Default for ChannelMessage<T> {
//   fn default() -> Self {
//     let (tx, rx) = crossbeam::channel::unbounded();
//     ChannelMessage { ch: (tx, rx) }
//   }
// }

// ----- task workers -----
/// One unit of work for [`spawn_worker`].
pub type Task = Box<dyn FnOnce() + Send + Sync + 'static>;

/// Spawn a dedicated thread that runs tasks in order.
///
/// Each task runs under `catch_unwind`, so a panicking task cannot kill the
/// thread: the next one still runs. Use this for per-view background work that
/// must not share a fate with the rest of the application.
pub fn spawn_worker(thread_name: impl Into<String>) -> crossbeam::channel::Sender<Task> {
  let (tx, rx) = crossbeam::channel::unbounded::<Task>();
  let name = thread_name.into();
  std::thread::Builder::new()
    .name(name)
    .spawn(move || {
      for task in rx {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
      }
    })
    .ok();
  tx
}

/// RAII flag: set on construction, cleared on drop, including during unwinding.
///
/// The usual shape is "one operation at a time" for a background refresh: the
/// guard makes forgetting to clear the flag on an early return impossible.
pub struct BusyGuard<'a>(&'a std::sync::atomic::AtomicBool);

impl<'a> BusyGuard<'a> {
  pub fn set(busy: &'a std::sync::atomic::AtomicBool) -> Self {
    busy.store(true, std::sync::atomic::Ordering::Release);
    BusyGuard(busy)
  }
}

impl Drop for BusyGuard<'_> {
  fn drop(&mut self) { self.0.store(false, std::sync::atomic::Ordering::Release); }
}

// ----- WorkerThread (generic over any Channel sender) -----
#[derive(Clone, Debug)]
pub struct WorkerThread<S> {
  tx: S,
}

impl<S> WorkerThread<S>
where
  S: UniChannel<Box<dyn FnOnce() + Send + Sync>>,
{
  pub fn new() -> Self {
    let (tx, rx) = S::create();

    std::thread::spawn(move || {
      for task in rx {
        task();
      }
      println!("Worker thread exiting.");
    });

    WorkerThread { tx }
  }

  pub fn send(&self, f: impl FnOnce() + Send + Sync + 'static) { self.tx.send(Box::new(f)); }
}

// Blanket Default implementation – no per‑type boilerplate
impl<S> Default for WorkerThread<S>
where
  S: UniChannel<Box<dyn FnOnce() + Send + Sync>>,
{
  fn default() -> Self { Self::new() }
}

#[derive(Clone, Debug)]
pub struct UniCh<T> {
  pub ch: (crossbeam::channel::Sender<T>, crossbeam::channel::Receiver<T>),
}

impl<T> Default for UniCh<T> {
  fn default() -> Self {
    let (tx, rx) = crossbeam::channel::unbounded();
    UniCh { ch: (tx, rx) }
  }
}

// pub trait UniversalSender<T> {
//   // Error type is only required to be Send (no Sync)
//   fn send(&self, msg: T) -> Result<(), Box<dyn std::error::Error + Send>>;
// }

// // crossbeam
// impl<T: Send + 'static> UniversalSender<T> for crossbeam::channel::Sender<T> {
//   fn send(&self, msg: T) -> Result<(), Box<dyn std::error::Error + Send>> { self.send(msg).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send>) }
// }

// // std::sync::mpsc
// impl<T: Send + 'static> UniversalSender<T> for std::sync::mpsc::Sender<T> {
//   fn send(&self, msg: T) -> Result<(), Box<dyn std::error::Error + Send>> { self.send(msg).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send>) }
// }

// // A unified error type (or just use Box<dyn Error>)
// pub type ChannelError = Box<dyn std::error::Error + Send>;

// pub trait SyncSender<T> {
//   fn send(&self, msg: T) -> Result<(), ChannelError>;
// }

// pub trait SyncReceiver<T> {
//   fn recv(&self) -> Result<T, ChannelError>;
// }

// // std::sync::mpsc
// impl<T: Send + 'static> SyncSender<T> for std::sync::mpsc::Sender<T> {
//   fn send(&self, msg: T) -> Result<(), ChannelError> { self.send(msg).map_err(|e| Box::new(e) as ChannelError) }
// }

// impl<T: Send + 'static> SyncReceiver<T> for std::sync::mpsc::Receiver<T> {
//   fn recv(&self) -> Result<T, ChannelError> { self.recv().map_err(|e| Box::new(e) as ChannelError) }
// }

// // crossbeam_channel
// impl<T: Send + 'static> SyncSender<T> for crossbeam::channel::Sender<T> {
//   fn send(&self, msg: T) -> Result<(), ChannelError> { self.send(msg).map_err(|e| Box::new(e) as ChannelError) }
// }

// impl<T: Send + 'static> SyncReceiver<T> for crossbeam::channel::Receiver<T> {
//   fn recv(&self) -> Result<T, ChannelError> { self.recv().map_err(|e| Box::new(e) as ChannelError) }
// }

// // You can add other channels like flume::Sender, etc., the same way.
