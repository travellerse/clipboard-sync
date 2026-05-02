/// A static variable that can be safely mutated, using a Mutex.  
/// Accessible with get/get_mut/set functions.
macro_rules! mustatex {
	($($viz:vis $name:ident: $Type:ty = $init:expr;)*) => {
		$(
			#[allow(unused)]
			$viz mod $name {
				use super::*;

				static INNER: std::sync::LazyLock<std::sync::Mutex<$Type>> =
					std::sync::LazyLock::new(|| std::sync::Mutex::new($init));

				pub fn set(x: $Type) {
					*INNER.lock().unwrap() = x;
				}

				pub fn get() -> impl std::ops::Deref<Target = $Type> {
					INNER.lock().unwrap()
				}

				pub fn get_mut() -> impl std::ops::DerefMut<Target = $Type> {
					INNER.lock().unwrap()
				}
			}
		)*
	};
}
pub(crate) use mustatex;
