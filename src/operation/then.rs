use crate::{Operation, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub enum Then<O, F, T> {
    First { inner: O, cb: Option<F> },
    Second(T),
}

impl<O, F, T, R> Operation<R> for Then<O, F, T>
where
    O: Operation<R>,
    F: for<'a> FnOnce(O::Output<'a>) -> T,
    T: Operation<R>,
    R: Request,
{
    type Output<'a> = T::Output<'a> where Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<T::Output<'a>, R>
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
