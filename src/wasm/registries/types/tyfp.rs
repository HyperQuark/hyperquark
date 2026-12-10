//! Functional programming in the type system. Or something like that.

use core::gca;
use core::marker::PhantomData;

#[macro_export]
macro_rules! ty_list {
    ($first:ty, $($rest:ty),*) => {($first, ty_list!($($rest),*))};
    ($first:ty) => {($first, ())};
    () => {()};
}

pub trait List {
    type Head;
    type Tail: List;

    type Concat<Other: List>: List;
}

impl List for () {
    type Head = !;
    type Tail = ();

    type Concat<Other: List> = Other;
}

impl<Head, Tail> List for (Head, Tail)
where
    Tail: List,
{
    type Head = Head;
    type Tail = Tail;

    type Concat<Other: List> = (Head, Tail::Concat<Other>);
}

pub trait ListLen {
    const LEN: usize;
    const LEN_SUC: usize = const { Self::LEN + 1 };
}

impl ListLen for () {
    const LEN: usize = 0;
}

impl<Head, Tail> ListLen for (Head, Tail)
where
    Tail: ListLen,
{
    const LEN: usize = Tail::LEN_SUC;
}

pub trait Reverse: List {
    type Reversed: List;
}

impl Reverse for () {
    type Reversed = ();
}

impl<Head, Tail> Reverse for (Head, Tail)
where
    Tail: Reverse,
{
    type Reversed = <Tail::Reversed as List>::Concat<(Head, ())>;
}

pub trait Bool {
    const BOOL: bool;
}

pub trait Func {
    type Func<T>;
}

pub trait Filter<Cond: Func>: List {
    type Filtered: List;
}

impl<Cond: Func> Filter<Cond> for () {
    type Filtered = ();
}

pub trait FilterResult<Cond: Func, const HEAD: bool> {
    type FilterResult: List;
}

impl<Cond, Head, Tail> FilterResult<Cond, true> for (Head, Tail)
where
    Tail: Filter<Cond>,
    Cond: Func,
{
    type FilterResult = (Head, Tail::Filtered);
}

impl<Cond, Head, Tail> FilterResult<Cond, false> for (Head, Tail)
where
    Tail: Filter<Cond>,
    Cond: Func,
{
    type FilterResult = Tail::Filtered;
}

impl<Cond, Head, Tail> Filter<Cond> for (Head, Tail)
where
    Tail: Filter<Cond>,
    Cond: Func,
    Cond::Func<Head>: Bool,
    (Head, Tail): FilterResult<Cond, gca!(<Cond::Func<Head> as Bool>::BOOL)>,
{
    type Filtered =
        <(Head, Tail) as FilterResult<Cond, gca!(<Cond::Func<Head> as Bool>::BOOL)>>::FilterResult;
}

pub trait All<Cond: Func>: List {
    const ALL: bool;
}

impl<Cond: Func> All<Cond> for () {
    const ALL: bool = true;
}

impl<Cond, Head, Tail> All<Cond> for (Head, Tail)
where
    Cond: Func,
    Cond::Func<Head>: Bool,
    Tail: All<Cond>,
{
    const ALL: bool = <Cond::Func<Head> as Bool>::BOOL && <Tail as All<Cond>>::ALL;
}

pub trait Any<Cond: Func>: List {
    const ANY: bool;
}

impl<Cond: Func> Any<Cond> for () {
    const ANY: bool = false;
}

impl<Cond, Head, Tail> Any<Cond> for (Head, Tail)
where
    Cond: Func,
    Cond::Func<Head>: Bool,
    Tail: Any<Cond>,
{
    const ANY: bool = <Cond::Func<Head> as Bool>::BOOL || <Tail as Any<Cond>>::ANY;
}

pub trait Map<F: Func>: List {
    type Mapped: List;
}

impl<F: Func> Map<F> for () {
    type Mapped = ();
}

impl<F: Func, Head, Tail: Map<F>> Map<F> for (Head, Tail) {
    type Mapped = (F::Func<Head>, Tail::Mapped);
}

pub trait ListItem<const I: usize> {
    type Get;
}

impl<const I: usize> ListItem<I> for () {
    type Get = !;
}

impl<Head, Tail> ListItem<0> for (Head, Tail) {
    type Get = Head;
}

pub struct ConstSat<const SAT: bool>;

pub trait True {}

impl True for ConstSat<true> {}

const GTZ<const I: usize>: bool = I > 0;
const PREC<const I: usize>: usize = if I > 0 {
    I - 1
} else {
    0 // TODO: make this panic instead if possible?
};

impl<const I: usize, Head, Tail> ListItem<I> for (Head, Tail)
where
    ConstSat<gca!(GTZ::<I>)>: True,
    Tail: ListItem<gca!(PREC::<I>)>,
{
    type Get = Tail::Get;
}

trait Refl<T> {}
impl<T> Refl<T> for T {}

pub struct EqFunc<T>(PhantomData<T>);

impl<U> Func for EqFunc<U> {
    type Func<T> = TyEqBool<T, U>;
}

pub struct TyEqBool<T, U>(PhantomData<(T, U)>);

impl<T, U> Bool for TyEqBool<T, U> {
    default const BOOL: bool = false;
}

impl<T, U> Bool for TyEqBool<T, U>
where
    T: Refl<U>,
{
    const BOOL: bool = true;
}

pub trait MaybeCons<const CONS: bool>: List {
    type MaybeConsed: List;
}

impl<Head, Tail: List> MaybeCons<true> for (Head, Tail) {
    type MaybeConsed = (Head, Tail);
}

impl<Head, Tail: List> MaybeCons<false> for (Head, Tail) {
    type MaybeConsed = Tail;
}

pub trait MakeUnique {
    type MadeUnique: List;
}

impl MakeUnique for () {
    type MadeUnique = ();
}

impl<Head, Tail> MakeUnique for (Head, Tail)
where
    Tail: List + MakeUnique + Any<EqFunc<Head>>,
    (Head, <Tail as MakeUnique>::MadeUnique): MaybeCons<gca!(<Tail as Any<EqFunc<Head>>>::ANY)>,
{
    type MadeUnique = <(Head, <Tail as MakeUnique>::MadeUnique) as MaybeCons<
        gca!(<Tail as Any<EqFunc<Head>>>::ANY),
    >>::MaybeConsed;
}
