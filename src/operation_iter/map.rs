use crate::{OperationIter, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub struct Map<T, F> {
    pub(crate) inner: T,
    pub(crate) cb: F,
}

impl<T, F, U, R> OperationIter<R> for Map<T, F>
where
    T: OperationIter<R>,
    F: FnMut(T::Item) -> U,
    R: Request,
{
    type Item = U;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        self.inner
            .process_next(provider)
            .map_output(|o| o.map(|o| (self.cb)(o)))
    }
}
