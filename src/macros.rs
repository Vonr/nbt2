#[doc(hidden)]
#[macro_export]
macro_rules! __owned_tag {
    ({ $($key:tt : $value:tt),* $(,)? }) => {{
        let v: [($crate::java_string::JavaString, $crate::OwnedTag); _] = [$(($crate::java_string::JavaString::from($key), owned_tag!(@value; $value)),)*];
        $crate::OwnedTag::from_iter(v)
    }};
    (@value; $ident:ident) => { $crate::OwnedTag::from($ident) };
    (@value; $lit:literal) => { $crate::OwnedTag::from($lit) };
    (@value; $other:tt) => { $crate::OwnedTag::from(owned_tag!($other)) };
    ([B; $($lit:literal),* $(,)?]) => { $crate::OwnedTag::ByteArray(::std::vec![$($lit),*]) };
    ([I; $($lit:literal),* $(,)?]) => { $crate::OwnedTag::IntArray(::std::vec![$($lit),*]) };
    ([L; $($lit:literal),* $(,)?]) => { $crate::OwnedTag::LongArray(::std::vec![$($lit),*]) };
    ([$($t:tt),* $(,)?]) => {{
        let v: [$crate::OwnedTag; _] = [$(owned_tag!(@value; $t)),*];
        $crate::OwnedTag::List($crate::OwnedList::from_iter(v))
    }};
    ($expr:expr) => { $crate::OwnedTag::from($expr) };
}

#[doc(inline)]
pub use __owned_tag as owned_tag;

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn owned() {
        assert_eq!(owned_tag!(8_i8), OwnedTag::Byte(8));
        assert_eq!(owned_tag!(16_i16), OwnedTag::Short(16));
        assert_eq!(owned_tag!(32_i32), OwnedTag::Int(32));
        assert_eq!(owned_tag!(64_i64), OwnedTag::Long(64));
        assert_eq!(owned_tag!(32_f32), OwnedTag::Float(32_f32));
        assert_eq!(owned_tag!(32_f64), OwnedTag::Double(32_f64));
        assert_eq!(owned_tag!([B; 1, 2, 3]), OwnedTag::ByteArray(vec![1, 2, 3]));
        assert_eq!(owned_tag!("test"), OwnedTag::String("test".into()));
        assert_eq!(
            owned_tag!([[I; 1, 2, 3]]),
            OwnedTag::List(OwnedList::IntArray(vec![vec![1, 2, 3]]))
        );
        assert_eq!(
            owned_tag!({"key": "value"}),
            OwnedTag::Compound(vec![("key".into(), "value".into())])
        );
        assert_eq!(owned_tag!([I; 1, 2, 3]), OwnedTag::IntArray(vec![1, 2, 3]));
        assert_eq!(owned_tag!([L; 1, 2, 3]), OwnedTag::LongArray(vec![1, 2, 3]));

        assert_eq!(
            owned_tag!({
                "test": "key",
                "another": 1,
                "list": ["hello", 2, [B; -128, 64, -32, 16, -8, 4, -2, 1], {"oh": "hello"}],
                "arr": [L; 10, 20, 30]
            }),
            OwnedTag::Compound(vec![
                ("test".into(), "key".into()),
                ("another".into(), OwnedTag::Int(1)),
                (
                    "list".into(),
                    OwnedTag::List(OwnedList::Compound(vec![
                        OwnedTag::String("hello".into()).wrap(),
                        OwnedTag::Int(2).wrap(),
                        OwnedTag::ByteArray(vec![-128, 64, -32, 16, -8, 4, -2, 1]).wrap(),
                        vec![("oh".into(), "hello".into())],
                    ]))
                ),
                ("arr".into(), OwnedTag::LongArray(vec![10, 20, 30])),
            ])
        );
    }
}
