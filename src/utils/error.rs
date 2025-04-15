/// Macro for defining error enums with automatic trait implementations
///
/// This macro creates an error enum with the specified variants and
/// automatically implements Debug, Display, and optionally Error traits.
#[macro_export]
macro_rules! define_error_enum {
    (
        $(#[$enum_meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident($payload_type:ty) => $message:expr
            ),* $(,)?
        }
    ) => {
        $(#[$enum_meta])*
        #[derive(Debug)]
        $vis enum $name {
            $(
                $(#[$variant_meta])*
                $variant($payload_type),
            )*
        }

        impl core::fmt::Display for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                match self {
                    $(
                        $name::$variant(msg) => write!(f, "{}: {}", $message, msg),
                    )*
                }
            }
        }

        #[cfg(feature = "std")]
        impl std::error::Error for $name {}
    };
}

/// Macro for creating error conversion implementations
///
/// This macro creates From implementations to convert between different error
/// types.
///
/// # Examples
///
/// ```
/// impl_error_conversions! {
///     // Convert io::Error to AppError::Io
///     std::io::Error => AppError::Io,
///     // Convert serde_json::Error to AppError::Json
///     serde_json::Error => AppError::Json,
/// }
/// ```
#[macro_export]
macro_rules! impl_error_conversions {
    ($(
        $from:ty => $to_type:ident::$to_variant:ident
    ),* $(,)?) => {
        $(
            impl From<$from> for $to_type {
                fn from(err: $from) -> Self {
                    $to_type::$to_variant(err.to_string())
                }
            }
        )*
    };
}

/// Macro for creating a Result type alias for a specific error type
///
/// # Examples
///
/// ```
/// define_result_type!(WalletResult, WalletError);
/// ```
#[macro_export]
macro_rules! define_result_type {
	($result_name:ident, $error_type:ty) => {
		/// Result type that uses the specified error type
		pub type $result_name<T = ()> = core::result::Result<T, $error_type>;
	};
}
