use crate::{OperationIter, OperationResult, Request, RequestProvider};

pub struct Once<T> {
    inner: Option<T>,
}

impl<T, R> OperationIter<R> for Once<T>
where
    R: Request,
{
    type Item = T;

    fn process_next<P>(&mut self, _provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        OperationResult::Output(self.inner.take())
    }
}

pub fn once<T>(value: T) -> Once<T> {
    Once { inner: Some(value) }
}
