// Implements TryFrom for `$to_prim` from the `$unit` type `$from_prim` value
macro_rules! __phys_unit_impl_try_from {
    ($unit:ty, $from_prim:ty => $($to_prim:ty),+) => {
        $( __phys_unit_impl_try_from![%$unit, $from_prim => $to_prim]; )+
    };

    (%$unit:ty, $from_prim:ty => $to_prim:ty) => {
        impl TryFrom<$unit> for $to_prim {
            type Error = $crate::Overflow;
            fn try_from(from: $unit) -> Result<$to_prim, Self::Error> { crate::paste! {
                match <$from_prim>::try_from(from).ok() {
                    Some(v) => $crate::Cast(v).[< checked_cast_to_ $to_prim>](),
                    None => Err($crate::Overflow(None)),
                }
            }}
        }
    };
}
pub(super) use __phys_unit_impl_try_from;
