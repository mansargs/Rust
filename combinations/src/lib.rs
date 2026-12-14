#[cfg(test)]
#[path = "tests.rs"]
mod tests;
pub struct Combinations;

impl Combinations {
    fn dfs<T: Clone>(
        slice: &[T],
        start: usize,
        k: usize,
        current: &mut Vec<T>,
        result: &mut Vec<Vec<T>>,
    ) {
        if current.len() == k {
            result.push(current.clone());
            return;
        }
        for i in start..slice.len() {
            current.push(slice[i].clone());
            Self::dfs(slice, i + 1, k, current, result);
            current.pop();
        }
    }

    pub fn generate<T: Clone>(slice: &[T], k: usize) -> Vec<Vec<T>> {
        let mut result = Vec::new();
        let mut current = Vec::new();
        if k > slice.len() {
            return result;
        }
        Self::dfs(slice, 0, k, &mut current, &mut result);
        result
    }
}
