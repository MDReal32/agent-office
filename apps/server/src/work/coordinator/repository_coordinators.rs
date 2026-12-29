use std::sync::{Arc, PoisonError, RwLock};

use indexmap::IndexMap;

use crate::session::office_session_service::OfficeSessionService;

type Coordinators = IndexMap<String, Arc<OfficeSessionService>>;

/// The coordinators of a home's repositories, by the repository's name, while a master talks with the owner.
#[derive(Debug)]
pub struct RepositoryCoordinators {
    coordinators: RwLock<Arc<Coordinators>>,
}

impl RepositoryCoordinators {
    pub fn new(coordinators: Coordinators) -> Self {
        Self {
            coordinators: RwLock::new(Arc::new(coordinators)),
        }
    }

    pub fn current(&self) -> Arc<Coordinators> {
        self.coordinators.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn replace(&self, coordinators: Coordinators) {
        *self.coordinators.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(coordinators);
    }
}
