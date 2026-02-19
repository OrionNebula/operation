use crate::{Operation, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub enum Then<O, F, T> {
    First { inner: O, cb: Option<F> },
    Second(T),
}

impl<O, F, T, R> Operation<R> for Then<O, F, T>
where
    O: Operation<R>,
    F: FnOnce(O::Output) -> T,
    T: Operation<R>,
    R: Request,
{
    type Output = T::Output;

    fn process<P>(&mut self, provider: &P) -> OperationResult<T::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        loop {
            match self {
                Self::First { inner, cb } => match inner.process(provider) {
                    OperationResult::Output(o) => {
                        *self = Self::Second((cb.take().unwrap())(o));
                        continue;
                    }
                    OperationResult::Request(req) => {
                        return OperationResult::Request(req);
                    }
                },
                Self::Second(op) => {
                    return op.process(provider);
                }
            }
        }
    }
}

pub enum AndThen<O, F, T> {
    First { inner: O, cb: Option<F> },
    Second(T),
}

impl<O, F, T, U, R, Ok, Err> Operation<R> for AndThen<O, F, T>
where
    O: Operation<R, Output = Result<Ok, Err>>,
    F: FnOnce(Ok) -> T,
    T: Operation<R, Output = Result<U, Err>>,
    R: Request,
{
    type Output = Result<U, Err>;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        loop {
            match self {
                Self::First { inner, cb } => match inner.process(provider) {
                    OperationResult::Output(Ok(o)) => {
                        *self = Self::Second((cb.take().unwrap())(o));
                        continue;
                    }
                    OperationResult::Output(Err(err)) => {
                        return OperationResult::Output(Err(err));
                    }
                    OperationResult::Request(req) => return OperationResult::Request(req),
                },
                Self::Second(op) => {
                    return op.process(provider);
                }
            }
        }
    }
}
