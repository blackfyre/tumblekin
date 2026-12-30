use super::*;

impl Liquid {
    pub fn set_state(&mut self, velocities: Vec<Vector>, drained: usize) {
        self.velocities = velocities;
        self.drained = drained;
    }

    pub fn searched_at(&self) -> &[Vector] {
        &self.searched_at
    }

    /// Repeats the last search at the places where it was made. The particles still have the order
    /// that it gave them, so it finds the same neighbours in the same order.
    pub fn make_exact(&mut self, pressures: Vec<f32>, searched_at: Vec<Vector>, terrain: &Terrain) {
        self.pressures = pressures;
        if !searched_at.is_empty() {
            self.predicted = searched_at;
            self.search(terrain);
        }
    }
}
