impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut res = vec![1; nums.len()];

        let mut running_left = nums[0];
        for i in 1..nums.len() {
            res[i] = running_left;
            running_left *= nums[i];
        }

        let mut running_right = nums[nums.len() - 1];
        for i in (0..nums.len() - 1).rev() {
            res[i] *= running_right;
            running_right *= nums[i];
        }

        res
    }
}
