use crate::{Operation, OperationResult, Request, RequestProvider};

#[derive(Debug, Clone, Copy)]
pub struct Value<T>(Option<T>);

impl<T, R> Operation<R> for Value<T>
where
    R: Request,
{
    type Output<'a> = T where Self: 'a;

    fn process<'a, P>(&mut self, _provider: &'a P) -> OperationResult<T, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        OperationResult::Output(
            self.0.take().expect(
                "cannot call 'process' on an operation that has already returned an output",
            ),
        )
    }
}

pub fn value<T>(val: T) -> Value<T> {
    Value(Some(val))
}
