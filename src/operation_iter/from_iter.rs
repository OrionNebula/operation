use crate::{OperationIter, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub struct FromIter<I>(I);

impl<I, R> OperationIter<R> for FromIter<I>
where
    I: Iterator,
    R: Request,
{
    type Item = I::Item;

    fn process_next<P>(&mut self, _provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        OperationResult::Output(self.0.next())
    }
}

pub fn from_iter<I>(iter: I) -> FromIter<I>
where
    I: Iterator,
{
    FromIter(iter)
}
