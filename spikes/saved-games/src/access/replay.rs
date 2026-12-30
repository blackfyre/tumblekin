use super::*;

impl Recording {
    /// Actions in the words of a recording.
    pub fn write_waiting(actions: &[Action]) -> Vec<String> {
        actions.iter().map(|a| Words(*a).to_string()).collect()
    }

    pub fn read_waiting(words: &[String]) -> Result<Vec<Action>, String> {
        words
            .iter()
            .map(|words| action(&format!("0 {words}")).map(|(_, action)| action))
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())
    }

    /// The recording as it was after so many ticks.
    pub fn until(&self, ticks: u32) -> Self {
        let mut part = self.clone();
        part.ticks = ticks;
        part.actions.retain(|(tick, _)| *tick < ticks);
        part
    }
}
