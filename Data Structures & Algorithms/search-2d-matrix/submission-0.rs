impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let n = matrix.partition_point(|x| *x.last().unwrap() < target);
        if n == matrix.len() {
            return false;
        }

        matrix[n].binary_search(&target).is_ok()
    }
}
