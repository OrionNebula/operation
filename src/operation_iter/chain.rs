use crate::{OperationIter, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub struct Chain<A, B> {
    pub(crate) first: Option<A>,
    pub(crate) second: B,
}

impl<A, B, R> OperationIter<R> for Chain<A, B>
where
    A: OperationIter<R>,
    B: OperationIter<R, Item = A::Item>,
    R: Request,
{
    type Item = A::Item;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        if let Some(first) = &mut self.first {
            match first.process_next(provider) {
                OperationResult::Output(Some(item)) => return OperationResult::Output(Some(item)),
                OperationResult::Output(None) => {
                    self.first = None;
                }
                OperationResult::Request(req) => return OperationResult::Request(req),
            }
        }

        self.second.process_next(provider)
    }
}
