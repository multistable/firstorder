// SPDX-License-Identifier: Apache-2.0
//! The suite that every store of objects is held to, the same for each: each clause is a function that a store's tests call with an empty store of that kind, and that asserts for them.

mod given;
mod lists;
mod puts;
mod reads;

pub(crate) use lists::{
    a_listing_is_in_the_order_of_the_keys_whatever_the_order_of_their_writes,
    a_listing_takes_a_prefix_of_text_that_may_end_inside_a_segment,
};
pub(crate) use puts::{
    ROUNDS, a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so,
    an_overwrite_replaces_the_object, of_two_creates_of_one_key_at_once_one_writes,
};
pub(crate) use reads::{
    a_delete_leaves_no_object_and_a_second_is_no_failure,
    a_get_and_a_head_of_a_key_that_holds_no_object_answer_none,
    a_get_and_a_head_read_what_a_put_wrote,
    a_key_whose_last_segment_is_the_longest_is_put_read_listed_and_deleted,
};
