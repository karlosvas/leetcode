// 242. Valid Anagram

use std::collections::HashMap;

use crate::easy::Solution;

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }

        let mut anagram: HashMap<char, i32> = HashMap::new();

        for c in s.chars() {
            *anagram.entry(c).or_insert(0) += 1;
        }

        for c in t.chars() {
            match anagram.get_mut(&c) {
                Some(val) if *val > 0 => *val -= 1,
                _ => return false,
            };
        }

        for c in s.chars() {
            match anagram.get(&c) {
                Some(val) if *val > 0 => return false,
                _ => {}
            }
        }

        true
    }
}

// Given two strings s and t, return true if t is an of s, and false otherwise.
//
//
// Example 1:
// Input: s = "anagram", t = "nagaram"
//
// Output: true
// Example 2:
//
// Input: s = "rat", t = "car"
// Output: false
//
// Constraints:
//     1 <= s.length, t.length <= 5 * 104
//     s and t consist of lowercase English letters.
//
// Follow up: What if the inputs contain Unicode characters? How would you adapt your solution to such a case?
