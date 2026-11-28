impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let mut res = format!("{}#", strs.len());

        for str in strs {
            res.push_str(&format!("{}#{}", str.len(), str));
        }

        res
    }

    pub fn decode(s: String) -> Vec<String> {
        let n_elements: usize = s[..s.find('#').unwrap()].parse().unwrap();

        let mut len_start = s.find('#').unwrap() + 1;
        (0..n_elements)
            .map(|_| {
                let rest = &s[len_start..];
                let len_end = rest.find('#').unwrap();
                let str_len: usize = rest[..len_end].parse().unwrap();

                len_start += len_end + 1 + str_len;

                rest[len_end + 1..len_end + 1 + str_len].to_string()
            })
            .collect()
    }
}
