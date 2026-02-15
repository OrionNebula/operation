use crate::{OperationResult, Request, RequestProvider};

mod next;
pub use next::Next;

mod map;
pub use map::Map;

mod then;

mod from_iter;
pub use from_iter::{FromIter, from_iter};

mod chain;
pub use chain::Chain;

mod flat_map;
pub use flat_map::FlatMap;

mod unfold;
pub use unfold::{Unfold, unfold};

pub trait OperationIter<R>
where
    R: Request,
{
    type Item;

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
    fn next(&mut self) -> Next<'_, Self> {
        Next { iter: self }
    }

    fn map<F, T>(self, cb: F) -> Map<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> T,
    {
        Map { inner: self, cb }
    }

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
}

impl<T, R> OperationIterExt<R> for T
where
    T: ?Sized + OperationIter<R>,
    R: Request,
{
}
