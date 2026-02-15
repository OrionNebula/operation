use crate::{OperationResult, Request, RequestProvider};

mod map;
use either::Either;
pub use map::Map;

mod then;
pub use then::Then;

mod value;
pub use value::{value, Value};

pub trait Operation<R>
where
    R: Request,
{
    type Output<'a>
    where
        Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<Self::Output<'a>, R>
    where
        P: ?Sized + RequestProvider<R>;
}

impl<T, R> Operation<R> for &mut T
where
    T: ?Sized + Operation<R>,
    R: Request,
{
    type Output<'a>
        = T::Output<'a>
    where
        Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<T::Output<'a>, R>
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
        F: for<'a> FnOnce(Self::Output<'a>) -> T,
    {
        Map {
            inner: self,
            cb: Some(cb),
        }
    }

    fn then<F, T>(self, cb: F) -> Then<Self, F, T>
    where
        Self: Sized,
        F: for<'a> FnOnce(Self::Output<'a>) -> T,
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
    for<'a> B: Operation<R, Output<'a> = A::Output<'a>> + 'a,
    R: Request,
{
    type Output<'a>
        = A::Output<'a>
    where
        Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<Self::Output<'a>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        match self {
            Either::Left(l) => l.process(provider),
            Either::Right(r) => r.process(provider),
        }
    }
}

pub trait OperationRef<R, T: ?Sized>
where
    for<'a> Self: Operation<R, Output<'a> = &'a T> + 'a,
    R: Request,
{
}

impl<R, T, O: ?Sized> OperationRef<R, O> for T where for<'a> T: Operation<R, Output<'a> = &'a O> + 'a, R: Request {
}

/*
impl<R, T> Operation<R> for T where T: ?Sized + OperationRef<R> {
    type Output<'a> = &'a T::Output where Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<Self::Output<'a>, R>
        where
            P: ?Sized + RequestProvider<R> {

    }
}
*/
