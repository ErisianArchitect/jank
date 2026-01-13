use super::{EngineWeak, EngineHandle};

pub struct ConnectionMetaInner {
    
}

pub struct ConnectionMeta {
    pub(crate) inner: Box<ConnectionMetaInner>,
}

impl ConnectionMeta {
    pub(crate) fn _new(
        
    ) -> Self {
        Self {
            inner: Box::new(ConnectionMetaInner {
                
            }),
        }
    }
}

pub struct Connection<'engine> {
    pub(crate) handle: EngineWeak,
    pub(crate) keep_alive: Option<EngineHandle>,
    pub(crate) metadata: ConnectionMeta,
    _phantom: ::core::marker::PhantomData<&'engine ()>,
}

impl<'engine> Connection<'engine> {
    pub(crate) fn _new(
        handle: EngineWeak,
        meta: ConnectionMeta,
    ) -> Self {
        Self {
            handle,
            keep_alive: None,
            metadata: meta,
            _phantom: ::core::marker::PhantomData,
        }
    }
    
    /// Keep the connection alive.
    pub fn open(&mut self) -> Result<(), ()> {
        match &mut self.keep_alive {
            Some(_) => (),
            keep_alive => *keep_alive = self.handle.upgrade(),
        }
        if self.keep_alive.is_some() {
            Ok(())
        } else {
            Err(())
        }
    }
    
    /// Drop the strong handle for the connection, allowing the engine to be dropped.
    pub fn close(&mut self) {
        self.keep_alive.take();
    }
    
    pub fn exec<R, F: FnOnce(EngineHandle) -> Result<R, ()>>(&self, f: F) -> Result<R, ()> {
        match self._get() {
            Some(handle) => f(handle),
            None => Err(()),
        }
    }
    
    pub(crate) fn _get(&self) -> Option<EngineHandle> {
        if let Some(handle) = &self.keep_alive {
            Some(handle.clone())
        } else {
            self.handle.upgrade()
        }
    }
}