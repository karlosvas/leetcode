// 283. Move Zeroes
// Easy

use crate::easy::Solution;

impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let after: usize = nums.len();
        nums.retain(|x| *x != 0);
        let diff: usize = after - nums.len();

        for _ in 0..diff {
            nums.push(0);
        }
    }
}

// Given an integer array nums, move all 0's to the end of it while maintaining the relative order of the non-zero elements.
//
// Note that you must do this in-place without making a copy of the array.
//
// Example 1:
//
// Input: nums = [0,1,0,3,12]
// Output: [1,3,12,0,0]
//
// Example 2:
//
// Input: nums = [0]
// Output: [0]
//
// Constraints:
//
//     1 <= nums.length <= 10^4
//     -2^31 <= nums[i] <= 2^31 - 1
//
// Follow-up: Could you minimize the total number of operations done?

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mut nums: Vec<i32>) -> Vec<i32> {
        Solution::move_zeroes(&mut nums);
        nums
    }

    crate::check_case!(c1, run(vec![0, 1, 0, 3, 12]), [1, 3, 12, 0, 0]);
    crate::check_case!(c2, run(vec![0]), [0]);
    crate::check_case!(c3, run(vec![1, 2, 3]), [1, 2, 3]);
    crate::check_case!(c4, run(vec![0, 0, 1]), [1, 0, 0]);
}
