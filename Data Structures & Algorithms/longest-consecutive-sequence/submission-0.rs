impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let mut set: HashSet<i32> = HashSet::from_iter(nums);

        let mut longest = 0;

        for num in set.iter() {
            if set.contains(&(num - 1)) {
                continue;
            }

            let mut count = 1;
            let mut n = num + 1;
            while set.contains(&n) {
                n += 1;
                count += 1;
            }
            longest = longest.max(count);
        }

        longest
    }
}
