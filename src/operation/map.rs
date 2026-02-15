use crate::{Operation, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub struct Map<O, F> {
    pub(crate) inner: O,
    pub(crate) cb: Option<F>,
}

impl<O, F, T, R> Operation<R> for Map<O, F>
where
    O: Operation<R>,
    F: for<'a> FnOnce(O::Output<'a>) -> T,
    R: Request,
{
    type Output<'a> = T where Self: 'a;

    fn process<'a, P>(&mut self, provider: &'a P) -> OperationResult<T, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        self.inner.process(provider).map_output(|o| {
            (self.cb.take().expect(
                "cannot call 'process' on an operation that has already produced an output",
            ))(o)
        })
    }
}
