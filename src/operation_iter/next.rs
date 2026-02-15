use crate::{Operation, OperationIter, OperationResult, Request, RequestProvider};

#[derive(Debug)]
pub struct Next<'a, I>
where
    I: ?Sized,
{
    pub(crate) iter: &'a mut I,
}

impl<I, R> Operation<R> for Next<'_, I>
where
    I: ?Sized + OperationIter<R>,
    R: Request,
{
    type Output<'a> = Option<I::Item> where Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<Option<I::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        self.iter.process_next(provider)
    }
}
