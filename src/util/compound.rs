//! Utilities for manipulating Compound tags.

use std::ops::Deref;

/// Removes entries with duplicate keys, keeping the last one.
///
/// Returns whether any keys were removed.
///
/// Calling this function again before mutating the input [`Vec`] will not mutate it further.
///
/// # Examples
///
/// ```
/// # use ::nbt2::util::compound::deduplicate_compound;
/// let mut v = vec![("a", 1)];
/// v.push(("b", 1));
/// v.push(("c", 1));
/// assert!(!deduplicate_compound(&mut v));
///
/// v.push(("a", 2));
/// assert!(deduplicate_compound(&mut v));
/// assert_eq!(&v, &[("a", 2), ("b", 1), ("c", 1)]);
///
/// assert!(!deduplicate_compound(&mut v));
/// ```
///
/// ```
/// # use ::nbt2::util::compound::deduplicate_compound;
/// for i in 6..1000 {
///     let mut v = (0..i).map(|i| (["a", "b", "c", "d", "e"][i % 5], i / 5)).collect();
///     assert!(deduplicate_compound(&mut v));
///     assert_eq!(
///         &v,
///         &[
///             ("a", (i - 1) / 5),
///             ("b", (i - 2) / 5),
///             ("c", (i - 3) / 5),
///             ("d", (i - 4) / 5),
///             ("e", (i - 5) / 5)
///         ]
///     );
/// }
/// ```
pub fn deduplicate_compound<K, V, R>(compound: &mut Vec<(R, V)>) -> bool
where
    K: PartialEq<K> + ?Sized,
    R: Deref<Target = K>,
{
    if compound.len() <= 1 {
        return false;
    }

    if compound.len() <= usize::BITS as usize {
        let mut to_remove: usize = 0;
        let mut idx = compound.len();
        while idx > 0 {
            let shifted = to_remove << (64 - idx);
            let skip = shifted.leading_ones().saturating_sub(1);
            idx -= 1 + skip as usize;
            if to_remove & (1 << idx) != 0 {
                continue;
            }

            let key = &*compound[idx].0;
            let mut first = idx;

            for (ridx, (k, _)) in compound.iter().enumerate().take(idx) {
                if key == &**k {
                    if first == idx {
                        first = ridx;
                    }
                    to_remove |= 1 << ridx;
                }
            }

            if first != idx {
                to_remove ^= 1 << first;
                to_remove |= 1 << idx;
                compound.swap(first, idx);
            }
        }

        if to_remove == 0 {
            return false;
        }

        let mut idx = 63;
        loop {
            let mut zeros = to_remove.leading_zeros();
            if zeros == 0 {
                let ones = to_remove.leading_ones();
                compound.drain(idx + 1 - ones as usize..=idx);
                zeros += ones;
            }

            to_remove <<= zeros;
            if to_remove == 0 {
                break;
            }

            idx -= zeros as usize;
        }

        return true;
    }

    // TODO: better implementation using Vec<usize> or similar.

    let mut to_remove = vec![false; compound.len()];
    let mut removed_any = false;
    let mut idx = compound.len();
    while idx > 0 {
        idx -= 1;
        if to_remove[idx] {
            continue;
        }

        let key = &*compound[idx].0;
        let mut first = idx;

        for (ridx, (k, _)) in compound.iter().enumerate().take(idx) {
            if key == &**k {
                to_remove[ridx] = true;
                if first == idx {
                    first = ridx;
                }
            }
        }

        if first != idx {
            removed_any = true;
            to_remove[first] = false;
            to_remove[idx] = true;
            compound.swap(first, idx);
        }
    }

    if !removed_any {
        return false;
    }

    for idx in (0..to_remove.len()).rev().filter(|e| to_remove[*e]) {
        compound.remove(idx);
    }

    true
}
