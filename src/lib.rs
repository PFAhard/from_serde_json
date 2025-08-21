#[macro_export]
/// Macros used for converting debug of serde_json::Value into strong type
/// Could produce errors, must be manually validated
/// Do not detect HashMap
macro_rules! from_serde_value {
    (@resolve Object $field:literal $($value:tt)*) => {
        paste::paste! {
            [< $field:camel >]
        }
    };
    (@resolve Array $field:literal) => {
        Vec<()>
    };
    (@resolve Array $field:literal $value_ident:ident ($($rest:tt)*), $($unused:tt)*) => {
        Vec<$crate::from_serde_value!(@resolve $value_ident $field $($rest)*)>
    };
    (@resolve Bool $field:literal $($value:tt)*) => {
        bool
    };
    (@resolve Number $field:literal $($value:tt)*) => {
        f64
    };
    (@resolve String $field:literal $($value:tt)*) => {
        String
    };
    (
        $name:literal: Object {
            $(
                $field:literal: $value_ident:ident $( { $($obj_value:tt)* })? $(( $($value:tt)* ))? $([ $($arr_value:tt)* ])?,
            )*
        }
    ) => {
        paste::paste! {
            #[derive(Debug, serde::Serialize, serde::Deserialize)]
            pub struct [< $name:camel >] {
                $(
                    pub [< $field >]: $crate::from_serde_value!(@resolve $value_ident $field $($($obj_value)*)? $($($value)*)?  $($($arr_value)*)?),
                )*
            }

            $(
                $(
                    $crate::from_serde_value! {
                        $field: Object {
                            $($obj_value)*
                        }
                    }
                )?
            )*
        }
    };
}
