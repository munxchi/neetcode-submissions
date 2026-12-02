impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut smallest = prices[0];
        let mut profit = 0;

        for price in prices.iter().skip(1) {
            if *price > smallest {
                profit = profit.max(*price - smallest);
            } else if *price < smallest {
                smallest = *price;
            }
        }

        profit
    }
}
