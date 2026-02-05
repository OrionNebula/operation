use core::{mem, ops::Bound};

use crate::{Operation, OperationResult};

pub trait Request {
    type Response: ?Sized;
}

pub trait RequestProvider<R>
where
    R: Request,
{
    fn request<'a>(&'a self, request: &R) -> Option<&'a R::Response>;
}

pub enum Apply<R, F> {
    Requesting { req: R, cb: F },
    Poisoned,
}

impl<R, F, T> Operation<R> for Apply<R, F>
where
    F: FnOnce(&R::Response) -> T,
    R: Request + Clone,
{
    type Output = T;

    fn process<P>(&mut self, provider: &P) -> OperationResult<Self::Output, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        match mem::replace(self, Self::Poisoned) {
            Self::Requesting { req, cb } => match provider.request(&req) {
                Some(o) => OperationResult::Output((cb)(o)),
                None => {
                    *self = Self::Requesting {
                        req: req.clone(),
                        cb,
                    };
                    OperationResult::Request(req)
                }
            },
            Self::Poisoned => {
                panic!("cannot call 'process' on an operation that has already produced an output")
            }
        }
    }
}

pub fn apply<R, F, T>(req: R, cb: F) -> Apply<R, F>
where
    R: Request + Clone,
    F: FnOnce(&R::Response) -> T,
{
    Apply::Requesting { req, cb }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DataRequest {
    pub offset: usize,
    pub size_hint: (Bound<usize>, Bound<usize>),
}

impl Request for DataRequest {
    type Response = [u8];
}
