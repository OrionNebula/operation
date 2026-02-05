use crate::{OperationIter, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub struct FlatMap<T, F, O> {
    pub(crate) inner: T,
    pub(crate) cb: F,
    pub(crate) current: Option<O>,
}

impl<T, F, O, R> OperationIter<R> for FlatMap<T, F, O>
where
    T: OperationIter<R>,
    F: FnMut(T::Item) -> O,
    O: OperationIter<R>,
    R: Request,
{
    type Item = O::Item;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        loop {
            match &mut self.current {
                Some(current) => match current.process_next(provider) {
                    OperationResult::Output(Some(item)) => {
                        return OperationResult::Output(Some(item));
                    }
                    OperationResult::Output(None) => {
                        self.current = None;
                        continue;
                    }
                    OperationResult::Request(req) => return OperationResult::Request(req),
                },
                None => match self.inner.process_next(provider) {
                    OperationResult::Output(Some(item)) => {
                        self.current = Some((self.cb)(item));
                        continue;
                    }
                    OperationResult::Output(None) => {
                        return OperationResult::Output(None);
                    }
                    OperationResult::Request(req) => return OperationResult::Request(req),
                },
            }
        }
    }
}
