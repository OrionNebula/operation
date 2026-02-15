use core::mem;

use crate::{Operation, OperationIter, OperationResult, Request, RequestProvider};

enum UnfoldState<T, O> {
    Processing(O),
    Complete(T),
    Empty,
}

impl<T, O> UnfoldState<T, O> {
    pub fn take_value(&mut self) -> Option<T> {
        match mem::replace(self, Self::Empty) {
            Self::Complete(v) => Some(v),
            Self::Processing(o) => {
                *self = Self::Processing(o);
                None
            }
            Self::Empty => None,
        }
    }

    pub fn operation_mut(&mut self) -> Option<&mut O> {
        match self {
            Self::Processing(op) => Some(op),
            _ => None,
        }
    }
}

pub struct Unfold<T, F, O> {
    f: F,
    state: UnfoldState<T, O>,
}

impl<R, T, F, O, Item> OperationIter<R> for Unfold<T, F, O>
where
    F: FnMut(T) -> O,
    for<'a> O: Operation<R, Output<'a> = Option<(Item, T)>> + 'a,
    R: Request
{
    type Item = Item;

    fn process_next<P>(&mut self, provider: &P) -> OperationResult<Option<Self::Item>, R>
        where
            P: ?Sized + RequestProvider<R> {
        if let Some(state) = self.state.take_value() {
            self.state = UnfoldState::Processing((self.f)(state));
        }

        let step = match self.state.operation_mut() {
            Some(op) => match op.process(provider) {
                OperationResult::Output(step) => step,
                OperationResult::Request(req) => return OperationResult::Request(req)
            },
            None => return OperationResult::Output(None)
        };

        match step {
            Some((item, next_state)) => {
                self.state = UnfoldState::Complete(next_state);
                OperationResult::Output(Some(item))
            },
            None => {
                self.state = UnfoldState::Empty;
                OperationResult::Output(None)
            }
        }
    }
}

pub fn unfold<R, T, F, O, Item>(init: T, f: F) -> Unfold<T, F, O>
where
    F: FnMut(T) -> O,
    for<'a> O: Operation<R, Output<'a> = Option<(Item, T)>> + 'a,
    R: Request
{
    Unfold {
        f,
        state: UnfoldState::Complete(init),
    }
}

