impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        let mut biggest_area = 0;
        let (mut start, mut end) = (0, height.len() - 1);

        while end > start {
            let start_height = height[start];
            let end_height = height[end];
            let area = (end - start) as i32 * start_height.min(end_height);

            biggest_area = biggest_area.max(area);

            if start_height < end_height {
                start += 1;
            } else {
                end -= 1;
            }
        }

        biggest_area
    }
}
