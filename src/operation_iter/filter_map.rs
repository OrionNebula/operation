use crate::{OperationIter, OperationResult, Request};

pub struct FilterMap<I, F> {
    pub(crate) inner: I,
    pub(crate) cb: F,
}

impl<I, F, U, R> OperationIter<R> for FilterMap<I, F>
where
    R: Request,
    I: OperationIter<R>,
    F: FnMut(I::Item) -> Option<U>,
{
    type Item = U;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + crate::RequestProvider<R>,
    {
        loop {
            match self.inner.process_next(provider) {
                OperationResult::Output(Some(item)) => match (self.cb)(item) {
                    Some(item) => return OperationResult::Output(Some(item)),
                    None => continue,
                },
                OperationResult::Output(None) => return OperationResult::Output(None),
                OperationResult::Request(req) => return OperationResult::Request(req),
            }
        }
    }
}
