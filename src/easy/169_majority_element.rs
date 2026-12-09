// 169. Majority Element
// Easy

use std::collections::HashMap;

use crate::easy::Solution;

impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut map: HashMap<i32, i32> = HashMap::new();
        let mut max = 0;
        let mut max_val = 0;

        for val in nums {
            *map.entry(val).or_insert(0) += 1;
            if map.get(&val).unwrap() > &max {
                max = map.get(&val).unwrap().clone();
                max_val = val.clone();
            }
        }

        max_val
    }
}

// Given an array nums of size n, return the majority element.
//
// The majority element is the element that appears more than ⌊n / 2⌋ times. You may assume that the majority element always exists in the array.
//
// Example 1:
//
// Input: nums = [3,2,3]
// Output: 3
//
// Example 2:
//
// Input: nums = [2,2,1,1,1,2,2]
// Output: 2
//
// Constraints:
//
//     n == nums.length
//     1 <= n <= 5 * 10^4
//     -10^9 <= nums[i] <= 10^9
//     The input is generated such that a majority element will exist in the array.
//
// Follow-up: Could you solve the problem in linear time and in O(1) space?
