/// Return `12` if `n` is even,
/// `13` if `n` is divisible by `3`,
/// `17` otherwise.
fn magic_number(n: u32) -> u32 {
    if n % 2 == 0 {
        12
    } else if n % 3 == 0 {
        13
    } else {
        17
    }
}

// The problem with above code is that an even number such as 6,
// divisible both by 2 and 3 will only return 12 always.
// A better approach is matching on both conditions at once lists
// every combination, so the overlap is spelled out instead of
// hidden in line order:

// fn magic_number(n: u32) -> u32 {
//     match (n % 2 == 0, n % 3 == 0) {
//         (true, _) => 12,       // even, whether or not divisible by 3
//         (false, true) => 13,   // odd and divisible by 3
//         (false, false) => 17,  // neither
//     }
// }

#[cfg(test)]
mod tests {
    use crate::magic_number;

    #[test]
    fn one() {
        assert_eq!(magic_number(1), 17);
    }

    #[test]
    fn two() {
        assert_eq!(magic_number(2), 12);
    }

    #[test]
    fn six() {
        assert_eq!(magic_number(6), 12);
    }

    #[test]
    fn nine() {
        assert_eq!(magic_number(9), 13);
    }

    #[test]
    fn high() {
        assert_eq!(magic_number(233), 17);
    }
}
