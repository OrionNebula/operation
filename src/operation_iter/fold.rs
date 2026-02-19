use core::ops::ControlFlow;

use crate::{Operation, OperationIter, OperationResult, Request, RequestProvider};

pub struct Fold<I, F, B> {
    pub(crate) inner: I,
    pub(crate) cb: F,
    pub(crate) state: Option<B>,
}

impl<I, F, B, R> Operation<R> for Fold<I, F, B>
where
    I: OperationIter<R>,
    F: FnMut(B, I::Item) -> B,
    R: Request,
{
    type Output = B;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        loop {
            match self.inner.process_next(provider) {
                OperationResult::Request(req) => return OperationResult::Request(req),
                OperationResult::Output(Some(item)) => {
                    self.state = Some((self.cb)(self.state.take().expect("poisoned"), item));
                    continue;
                }
                OperationResult::Output(None) => {
                    return OperationResult::Output(self.state.take().expect("poisoned"));
                }
            }
        }
    }
}

pub struct TryFold<I, F, C> {
    pub(crate) inner: I,
    pub(crate) cb: F,
    pub(crate) state: Option<C>,
}

impl<I, F, B, C, R> Operation<R> for TryFold<I, F, C>
where
    I: OperationIter<R>,
    F: FnMut(C, I::Item) -> ControlFlow<B, C>,
    R: Request,
{
    type Output = ControlFlow<B, C>;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        loop {
            match self.inner.process_next(provider) {
                OperationResult::Request(req) => return OperationResult::Request(req),
                OperationResult::Output(Some(item)) => {
                    match (self.cb)(self.state.take().expect("poisoned"), item) {
                        ControlFlow::Continue(c) => {
                            self.state = Some(c);
                            continue;
                        }
                        ControlFlow::Break(b) => {
                            return OperationResult::Output(ControlFlow::Break(b));
                        }
                    }
                }
                OperationResult::Output(None) => {
                    return OperationResult::Output(ControlFlow::Continue(
                        self.state.take().expect("poisoned"),
                    ));
                }
            }
        }
    }
}
