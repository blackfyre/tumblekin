use super::*;

impl Terrain {
    pub fn handles(&self) -> &Vec<Vec<ColliderHandle>> {
        &self.colliders
    }

    pub fn set_handles(&mut self, handles: Vec<Vec<ColliderHandle>>) {
        self.colliders = handles;
    }
}
