use core::ops::ControlFlow;

use crate::{OperationResult, Request, RequestProvider};

mod next;
use either::Either;
pub use next::Next;

mod map;
pub use map::Map;

mod from_iter;
pub use from_iter::{FromIter, from_iter};

mod chain;
pub use chain::Chain;

mod flat_map;
pub use flat_map::FlatMap;

mod unfold;
pub use unfold::{Unfold, unfold};

mod collect;
pub use collect::Collect;

mod find;
pub use find::Find;

mod fold;
pub use fold::{Fold, TryFold};

mod once;
pub use once::{Once, once};

mod filter_map;
pub use filter_map::FilterMap;

/// A unit of sans-io processing that may return a sequence of values
pub trait OperationIter<R>
where
    R: Request,
{
    /// The element type of this sequence
    type Item;

    /// Attempt to produce the next value in the sequence using the given RequestProvider.
    /// Once this returns OperationResult::Output(None), the sequence has ended.
    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>;
}

impl<T, R> OperationIter<R> for &mut T
where
    T: ?Sized + OperationIter<R>,
    R: Request,
{
    type Item = T::Item;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        (*self).process_next(provider)
    }
}

pub trait OperationIterExt<R>: OperationIter<R>
where
    R: Request,
{
    /// An Operation that returns the next element in the sequence.
    fn next(&mut self) -> Next<'_, Self> {
        Next { iter: self }
    }

    /// Transform each element of this sequence using a closure.
    fn map<F, T>(self, cb: F) -> Map<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> T,
    {
        Map { inner: self, cb }
    }

    /// Create a new sequence by concatenating this one with another.
    fn chain<B>(self, next: B) -> Chain<Self, B>
    where
        Self: Sized,
        B: OperationIter<R, Item = Self::Item>,
    {
        Chain {
            first: Some(self),
            second: next,
        }
    }

    /// Create a new sequence by mapping each element of this one to another and repeatedly
    /// concatenating.
    fn flat_map<F, T>(self, cb: F) -> FlatMap<Self, F, T>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> T,
        T: OperationIter<R>,
    {
        FlatMap {
            inner: self,
            cb,
            current: None,
        }
    }

    /// An Operation that returns the first element to satisfy the given predicate.
    fn find<F>(self, cb: F) -> Find<Self, F>
    where
        Self: Sized,
        F: FnMut(&Self::Item) -> bool,
    {
        Find { inner: self, cb }
    }

    /// An Operation that combines each element of this sequence into a single value using the
    /// provided closure.
    fn fold<F, B>(self, initial: B, cb: F) -> Fold<Self, F, B>
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        Fold {
            inner: self,
            cb,
            state: Some(initial),
        }
    }

    /// An Operation that combines each element of this sequence into a single value using the
    /// provided closure. Unlike `fold`, this has the opportunity to return early.
    fn try_fold<F, B, C>(self, initial: C, cb: F) -> TryFold<Self, F, C>
    where
        Self: Sized,
        F: FnMut(C, Self::Item) -> ControlFlow<B, C>,
    {
        TryFold {
            inner: self,
            cb,
            state: Some(initial),
        }
    }

    /// Create a new sequence by transforming (and optionally discarding) the elements of this
    /// sequence using the provided closure.
    fn filter_map<F, U>(self, cb: F) -> FilterMap<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> U,
    {
        FilterMap { inner: self, cb }
    }

    /// An Operation that accumulates all elements of this sequence into a collection.
    fn collect<C>(self) -> Collect<Self, C>
    where
        Self: Sized,
        C: Default,
    {
        Collect {
            inner: self,
            container: Some(Default::default()),
        }
    }
}

impl<T, R> OperationIterExt<R> for T
where
    T: ?Sized + OperationIter<R>,
    R: Request,
{
}

impl<A, B, R> OperationIter<R> for Either<A, B>
where
    A: OperationIter<R>,
    B: OperationIter<R, Item = A::Item>,
    R: Request,
{
    type Item = A::Item;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        match self {
            Either::Left(left) => left.process_next(provider),
            Either::Right(right) => right.process_next(provider),
        }
    }
}
