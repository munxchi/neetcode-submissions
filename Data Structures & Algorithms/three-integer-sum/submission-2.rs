impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut res: Vec<Vec<i32>> = Vec::new();

        let mut nums = nums;
        nums.sort_unstable();

        for (i, &num) in nums.iter().enumerate() {
            if i > 0 && num == nums[i - 1] {
                continue;
            }

            let mut start = i + 1;
            if start == nums.len() {
                break;
            }

            let mut end = nums.len() - 1;

            let target = -num;
            while end > start {
                let sum = nums[start] + nums[end];

                if sum > target {
                    end -= 1;
                } else if sum == target {
                    res.push(vec![num, nums[start], nums[end]]);
                    break;
                } else {
                    start += 1;
                }
            }
        }

        res
    }
}
