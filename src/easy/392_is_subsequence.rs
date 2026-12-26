// 392. Is Subsequence
// Easy

use crate::easy::Solution;

impl Solution {
    pub fn is_subsequence(s: String, t: String) -> bool {
        let mut iterator = t.chars();

        for c in s.chars() {
            let mut founded: bool = false;

            for val in iterator.by_ref() {
                if c == val {
                    founded = true;
                    break;
                }
            }

            if !founded {
                return false;
            }
        }

        true
    }
}

// Given two strings s and t, return true if s is a subsequence of t, or false otherwise.
//
// A subsequence of a string is a new string that is formed from the original string by deleting some (can be none) of the characters without disturbing the relative positions of the remaining characters. (i.e., "ace" is a subsequence of "abcde" while "aec" is not).
//
// Example 1:
//
// Input: s = "abc", t = "ahbgdc"
// Output: true
//
// Example 2:
//
// Input: s = "axc", t = "ahbgdc"
// Output: false
//
// Constraints:
//
//     0 <= s.length <= 100
//     0 <= t.length <= 10^4
//     s and t consist only of lowercase English letters.
//
// Follow-up: Suppose there are lots of incoming s, say s1, s2, ..., sk where k >= 10^9, and you want to check one by one to see if t has its subsequence. In this scenario, how would you change your code?

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str, t: &str) -> bool {
        Solution::is_subsequence(s.to_string(), t.to_string())
    }

    crate::check_case!(c1, run("abc", "ahbgdc"), true);
    crate::check_case!(c2, run("axc", "ahbgdc"), false);
    crate::check_case!(c3, run("", "ahbgdc"), true);
    crate::check_case!(c4, run("abc", ""), false);
    crate::check_case!(c5, run("aec", "abcde"), false);
    crate::check_case!(c6, run("aa", "ab"), false);
}
