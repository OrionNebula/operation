use crate::{OperationResult, Request, RequestProvider};

mod map;
use either::Either;
pub use map::Map;

mod then;
pub use then::{AndThen, Then};

mod value;
pub use value::{Value, value};

/// A unit of sans-io processing that returns a scalar value
pub trait Operation<R>
where
    R: Request,
{
    /// The result of this operation
    type Output;

    /// Attempt to execute the operation using the given RequestProvider.
    ///
    /// # Panics
    /// This function is allowed to panic if it is called after OperationResult::Output is
    /// returned.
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

    fn process<P>(&mut self, provider: &P) -> OperationResult<T::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        (*self).process(provider)
    }
}

/// Helpful extension methods common to all Operations.
/// It is not possible to implement this trait manually.
pub trait OperationExt<R>: Operation<R>
where
    R: Request,
{
    /// Transform the output of an Operation using a closure.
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

    /// Construct and execute another operation based on the result of this one after it returns.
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

    /// Construct and execute another operation based on the result of this one, where both return
    /// a Result. If Result::Err is returned from the first operation, the second one is not
    /// executed and the error value is returned immediately.
    fn and_then<F, T, Ok, Err, U>(self, cb: F) -> AndThen<Self, F, T>
    where
        Self: Sized + Operation<R, Output = Result<Ok, Err>>,
        F: FnOnce(Ok) -> T,
        T: Operation<R, Output = Result<U, Err>>,
    {
        AndThen::First {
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
