#[macro_export]
macro_rules! define_default_output {
    ($struct:ident) => {
        impl Default for $struct {
            fn default() -> Self {
                $struct {
                    result: Some(Vec::new()),
                }
            }
        }
    };
    ($struct:ident, $value:expr) => {
        impl Default for $struct {
            fn default() -> Self {
                $struct {
                    result: Some($value),
                }
            }
        }
    };
}
#[macro_export]
macro_rules! copy_fields {
    ($source_struct:ident, $dest_struct:ident, $($field:ident), *) => {
        $dest_struct {
            $( $field: $source_struct.$field, )*
        }
    }
}
