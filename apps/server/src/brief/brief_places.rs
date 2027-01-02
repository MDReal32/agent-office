use std::sync::{Arc, PoisonError, RwLock};

use super::brief_place::BriefPlace;

/// The repositories that have a brief, which may become more while the office runs.
#[derive(Debug)]
pub struct BriefPlaces {
    places: RwLock<Arc<Vec<BriefPlace>>>,
}

impl BriefPlaces {
    pub fn new(places: Vec<BriefPlace>) -> Self {
        Self {
            places: RwLock::new(Arc::new(places)),
        }
    }

    pub fn current(&self) -> Arc<Vec<BriefPlace>> {
        self.places.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn replace(&self, places: Vec<BriefPlace>) {
        *self.places.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(places);
    }
}
