use crate::{OperationResult, Request, RequestProvider};

mod map;
use either::Either;
pub use map::Map;

mod then;
pub use then::Then;

mod value;
pub use value::{Value, value};

pub trait Operation<R>
where
    R: Request,
{
    type Output;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>;
}

impl<T, R> Operation<R> for &mut T
where
    T: ?Sized + Operation<R>,
    R: Request,
{
    type Output = T::Output;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        (*self).process(provider)
    }
}

pub trait OperationExt<R>: Operation<R>
where
    R: Request,
{
    fn map<F, T>(self, cb: F) -> Map<Self, F>
    where
        Self: Sized,
        F: FnOnce(Self::Output) -> T,
    {
        Map {
            inner: self,
            cb: Some(cb),
        }
    }

    fn then<F, T>(self, cb: F) -> Then<Self, F, T>
    where
        Self: Sized,
        F: FnOnce(Self::Output) -> T,
        T: Operation<R>,
    {
        Then::First {
            inner: self,
            cb: Some(cb),
        }
    }
}

impl<T, R> OperationExt<R> for T
where
    T: Operation<R>,
    R: Request,
{
}

impl<A, B, R> Operation<R> for Either<A, B>
where
    A: Operation<R>,
    B: Operation<R, Output = A::Output>,
    R: Request,
{
    type Output = A::Output;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        match self {
            Either::Left(l) => l.process(provider),
            Either::Right(r) => r.process(provider),
        }
    }
}

