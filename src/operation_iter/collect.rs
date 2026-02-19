use crate::{Operation, OperationIter, OperationResult, Request};

pub struct Collect<I, C> {
    pub(crate) inner: I,
    pub(crate) container: Option<C>,
}

impl<I, C, R> Operation<R> for Collect<I, C>
where
    I: OperationIter<R>,
    R: Request,
    C: Extend<I::Item>,
{
    type Output = C;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + crate::RequestProvider<R>,
    {
        loop {
            match self.inner.process_next(provider) {
                OperationResult::Request(req) => return OperationResult::Request(req),
                OperationResult::Output(Some(item)) => {
                    self.container
                        .as_mut()
                        .expect("cannot call process after a result has been returned")
                        .extend([item]);
                }
                OperationResult::Output(None) => {
                    return OperationResult::Output(
                        self.container
                            .take()
                            .expect("cannot call process after a result has been returned"),
                    );
                }
            }
        }
    }
}
