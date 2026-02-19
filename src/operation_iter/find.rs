use crate::{Operation, OperationIter, OperationResult, Request, RequestProvider};

pub struct Find<I, F> {
    pub(crate) inner: I,
    pub(crate) cb: F,
}

impl<I, F, R> Operation<R> for Find<I, F>
where
    I: OperationIter<R>,
    R: Request,
    F: FnMut(&I::Item) -> bool,
{
    type Output = Option<I::Item>;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        loop {
            match self.inner.process_next(provider) {
                OperationResult::Request(req) => return OperationResult::Request(req),
                OperationResult::Output(Some(item)) => {
                    if (self.cb)(&item) {
                        return OperationResult::Output(Some(item));
                    }
                }
                OperationResult::Output(None) => return OperationResult::Output(None),
            }
        }
    }
}
