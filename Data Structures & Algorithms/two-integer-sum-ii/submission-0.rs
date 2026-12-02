impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let res = vec![0; 2];

        let mut start = 0;
        let mut end = numbers.len() - 1;

        while end > start {
            let sum = numbers[start] + numbers[end];
            if sum > target {
                end -= 1;
            } else if sum == target {
                return vec![start as i32 + 1, end as i32 + 1];
            } else {
                start += 1;
            }
        }

        res
    }
}
