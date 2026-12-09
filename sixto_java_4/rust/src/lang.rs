// ---- minimal "core" so the crate can be built without the wasm32 standard library ----
#[lang = "pointee_sized"] pub trait PointeeSized {}
#[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
#[lang = "sized"] pub trait Sized: MetaSized {}
#[lang = "copy"] pub trait Copy {}
#[lang = "legacy_receiver"] pub trait LegacyReceiver {}
impl<T: PointeeSized> LegacyReceiver for &T {}
impl<T: PointeeSized> LegacyReceiver for &mut T {}
#[lang = "sync"] pub unsafe trait Sync {}
#[lang = "freeze"] pub unsafe auto trait Freeze {}
#[lang = "unsize"] pub trait Unsize<T: PointeeSized>: PointeeSized {}
#[lang = "coerce_unsized"] pub trait CoerceUnsized<T> {}
impl<'a, 'b: 'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<&'a U> for &'b T {}
impl<'a, 'b: 'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<&'a mut U> for &'b mut T {}
impl<T, const N: usize> Unsize<[T]> for [T; N] {}

#[lang = "add"] pub trait Add<R = Self> { type Output; fn add(self, r: R) -> Self::Output; }
#[lang = "sub"] pub trait Sub<R = Self> { type Output; fn sub(self, r: R) -> Self::Output; }
#[lang = "mul"] pub trait Mul<R = Self> { type Output; fn mul(self, r: R) -> Self::Output; }
#[lang = "div"] pub trait Div<R = Self> { type Output; fn div(self, r: R) -> Self::Output; }
#[lang = "rem"] pub trait Rem<R = Self> { type Output; fn rem(self, r: R) -> Self::Output; }
#[lang = "neg"] pub trait Neg { type Output; fn neg(self) -> Self::Output; }
#[lang = "not"] pub trait Not { type Output; fn not(self) -> Self::Output; }
#[lang = "bitand"] pub trait BitAnd<R = Self> { type Output; fn bitand(self, r: R) -> Self::Output; }
#[lang = "bitor"] pub trait BitOr<R = Self> { type Output; fn bitor(self, r: R) -> Self::Output; }
#[lang = "bitxor"] pub trait BitXor<R = Self> { type Output; fn bitxor(self, r: R) -> Self::Output; }
#[lang = "shl"] pub trait Shl<R = Self> { type Output; fn shl(self, r: R) -> Self::Output; }
#[lang = "shr"] pub trait Shr<R = Self> { type Output; fn shr(self, r: R) -> Self::Output; }
#[lang = "add_assign"] pub trait AddAssign<R = Self> { fn add_assign(&mut self, r: R); }
#[lang = "sub_assign"] pub trait SubAssign<R = Self> { fn sub_assign(&mut self, r: R); }
#[lang = "mul_assign"] pub trait MulAssign<R = Self> { fn mul_assign(&mut self, r: R); }
#[lang = "div_assign"] pub trait DivAssign<R = Self> { fn div_assign(&mut self, r: R); }
#[lang = "shl_assign"] pub trait ShlAssign<R = Self> { fn shl_assign(&mut self, r: R); }
#[lang = "shr_assign"] pub trait ShrAssign<R = Self> { fn shr_assign(&mut self, r: R); }
#[lang = "bitor_assign"] pub trait BitOrAssign<R = Self> { fn bitor_assign(&mut self, r: R); }
#[lang = "bitand_assign"] pub trait BitAndAssign<R = Self> { fn bitand_assign(&mut self, r: R); }
#[lang = "eq"] pub trait PartialEq<R: PointeeSized = Self>: PointeeSized {
    fn eq(&self, o: &R) -> bool;
    fn ne(&self, o: &R) -> bool { !self.eq(o) }
}
#[lang = "partial_ord"] pub trait PartialOrd<R: PointeeSized = Self>: PartialEq<R> + PointeeSized {
    fn lt(&self, o: &R) -> bool; fn le(&self, o: &R) -> bool; fn gt(&self, o: &R) -> bool; fn ge(&self, o: &R) -> bool;
}
#[lang = "index"] pub trait Index<I> { type Output: PointeeSized; fn index(&self, i: I) -> &Self::Output; }
#[lang = "index_mut"] pub trait IndexMut<I>: Index<I> { fn index_mut(&mut self, i: I) -> &mut Self::Output; }

macro_rules! num_ops { ($($t:ty)*) => { $(
    unsafe impl Sync for $t {}
    impl Copy for $t {}
    impl Add for $t { type Output = $t; fn add(self, r: $t) -> $t { self + r } }
    impl Sub for $t { type Output = $t; fn sub(self, r: $t) -> $t { self - r } }
    impl Mul for $t { type Output = $t; fn mul(self, r: $t) -> $t { self * r } }
    impl Div for $t { type Output = $t; fn div(self, r: $t) -> $t { self / r } }
    impl AddAssign for $t { fn add_assign(&mut self, r: $t) { *self = *self + r } }
    impl SubAssign for $t { fn sub_assign(&mut self, r: $t) { *self = *self - r } }
    impl MulAssign for $t { fn mul_assign(&mut self, r: $t) { *self = *self * r } }
    impl DivAssign for $t { fn div_assign(&mut self, r: $t) { *self = *self / r } }
    impl PartialEq for $t { fn eq(&self, o: &$t) -> bool { *self == *o } fn ne(&self, o: &$t) -> bool { *self != *o } }
    impl PartialOrd for $t {
        fn lt(&self, o: &$t) -> bool { *self < *o } fn le(&self, o: &$t) -> bool { *self <= *o }
        fn gt(&self, o: &$t) -> bool { *self > *o } fn ge(&self, o: &$t) -> bool { *self >= *o }
    }
)* } }
macro_rules! int_ops { ($($t:ty)*) => { $(
    impl Rem for $t { type Output = $t; fn rem(self, r: $t) -> $t { self % r } }
    impl BitAnd for $t { type Output = $t; fn bitand(self, r: $t) -> $t { self & r } }
    impl BitOr for $t { type Output = $t; fn bitor(self, r: $t) -> $t { self | r } }
    impl BitXor for $t { type Output = $t; fn bitxor(self, r: $t) -> $t { self ^ r } }
    impl Shl<u32> for $t { type Output = $t; fn shl(self, r: u32) -> $t { self << r } }
    impl Shr<u32> for $t { type Output = $t; fn shr(self, r: u32) -> $t { self >> r } }
    impl Shl<i32> for $t { type Output = $t; fn shl(self, r: i32) -> $t { self << r } }
    impl Shr<i32> for $t { type Output = $t; fn shr(self, r: i32) -> $t { self >> r } }
    impl Not for $t { type Output = $t; fn not(self) -> $t { !self } }
    impl BitOrAssign for $t { fn bitor_assign(&mut self, r: $t) { *self = *self | r } }
    impl BitAndAssign for $t { fn bitand_assign(&mut self, r: $t) { *self = *self & r } }
    impl ShlAssign<u32> for $t { fn shl_assign(&mut self, r: u32) { *self = *self << r } }
    impl ShrAssign<u32> for $t { fn shr_assign(&mut self, r: u32) { *self = *self >> r } }
)* } }
num_ops! { i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64 }
int_ops! { i8 i16 i32 i64 isize u8 u16 u32 u64 usize }
impl Neg for f32 { type Output = f32; fn neg(self) -> f32 { -self } }
impl Neg for i32 { type Output = i32; fn neg(self) -> i32 { -self } }
impl Copy for bool {}
impl Not for bool { type Output = bool; fn not(self) -> bool { !self } }
impl PartialEq for bool { fn eq(&self, o: &bool) -> bool { *self == *o } }
impl BitAnd for bool { type Output = bool; fn bitand(self, r: bool) -> bool { self & r } }
impl BitOr for bool { type Output = bool; fn bitor(self, r: bool) -> bool { self | r } }
unsafe impl<T: Sync, const N: usize> Sync for [T; N] {}
impl<T, const N: usize> Index<usize> for [T; N] { type Output = T; fn index(&self, i: usize) -> &T { &self[i] } }
impl<T, const N: usize> IndexMut<usize> for [T; N] { fn index_mut(&mut self, i: usize) -> &mut T { &mut self[i] } }

#[lang = "panic_bounds_check"]
fn panic_bounds_check(_i: usize, _l: usize) -> ! { loop {} }

#[lang = "drop_glue"]
#[allow(unconditional_recursion)]
pub unsafe fn drop_in_place<T: PointeeSized>(to_drop: *mut T) { drop_in_place(to_drop) }

#[lang = "panic_location"]
pub struct Location<'a> { pub file: &'a str, pub line: u32, pub col: u32 }

impl<T: Copy, const N: usize> Copy for [T; N] {}
#[lang = "bitxor_assign"] pub trait BitXorAssign<R = Self> { fn bitxor_assign(&mut self, r: R); }
macro_rules! xor_assign { ($($t:ty)*) => { $( impl BitXorAssign for $t { fn bitxor_assign(&mut self, r: $t) { *self = *self ^ r } } )* } }
xor_assign! { u32 i32 u8 u16 usize }

#[lang = "panic_const_div_by_zero"] fn panic_div_zero() -> ! { loop {} }
#[lang = "panic_const_rem_by_zero"] fn panic_rem_zero() -> ! { loop {} }
#[lang = "panic_const_div_overflow"] fn panic_div_ovf() -> ! { loop {} }
#[lang = "panic_const_rem_overflow"] fn panic_rem_ovf() -> ! { loop {} }
#[lang = "panic_const_add_overflow"] fn panic_add_ovf() -> ! { loop {} }
#[lang = "panic_const_sub_overflow"] fn panic_sub_ovf() -> ! { loop {} }
#[lang = "panic_const_mul_overflow"] fn panic_mul_ovf() -> ! { loop {} }
#[lang = "panic_const_shl_overflow"] fn panic_shl_ovf() -> ! { loop {} }
#[lang = "panic_const_shr_overflow"] fn panic_shr_ovf() -> ! { loop {} }
#[lang = "panic_const_neg_overflow"] fn panic_neg_ovf() -> ! { loop {} }
