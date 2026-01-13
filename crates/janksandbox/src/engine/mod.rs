pub mod connection;
pub mod error;

use std::sync::{Arc, Weak};
use dashmap::DashMap;

use connection::Connection;
use error::{Error, Result};

use crate::engine::connection::ConnectionMeta;

// There is one single engine authority. It is accessed through Connection objects.

#[derive(Debug)]
pub struct EngineInner {
    
}

// EngineHandle acts as the proxy that accesses `EngineInner`.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    inner: Arc<EngineInner>,
}

#[derive(Debug, Clone)]
pub struct EngineWeak {
    inner: Weak<EngineInner>,
}

impl EngineWeak {
    #[inline]
    pub(crate) fn _new(inner: Weak<EngineInner>) -> Self {
        Self {
            inner,
        }
    }
    
    #[inline]
    pub fn upgrade(&self) -> Option<EngineHandle> {
        self.inner.upgrade().map(|handle| EngineHandle::_new(handle))
    }
}

impl EngineHandle {
    #[inline]
    pub(crate) fn _new(inner: Arc<EngineInner>) -> Self {
        Self {
            inner,
        }
    }
    
    #[inline]
    pub fn downgrade(handle: &EngineHandle) -> EngineWeak {
        EngineWeak::_new(Arc::downgrade(&handle.inner))
    }
}

pub struct Engine {
    handle: EngineHandle,
}

impl Engine {
    pub fn connect(&self, meta: Option<ConnectionMeta>) -> Connection {
        Connection::_new(EngineHandle::downgrade(&self.handle), ConnectionMeta::_new())
    }
}