//! Types/functions related to requests for more data

use crate::{Operation, OperationResult};
use core::mem;
use core::task::Poll;

pub mod provider;

/// A request for data and the expected response to that request
pub trait Request: 'static {
    /// The type of the response to a request of this type
    type Response: ?Sized + 'static;
}

/// Encapsulates logic for satisfying data requests
pub trait RequestProvider<R>
where
    R: Request,
{
    /// Request data and get a reference to the response, if available.
    fn request<'a>(&'a self, request: &R) -> Poll<&'a R::Response>;
}

/// An Operation that will make a request and apply a closure to transform the response
pub enum Apply<R, F> {
    /// Request is not yet satisfied
    Requesting {
        /// Request
        req: R,
        /// Callback
        cb: F
    },
    /// Request has been satisfied already, this Operation is no longer valid
    Poisoned,
}

impl<R, F, T> Operation<R> for Apply<R, F>
where
    F: for<'a> FnOnce(&'a R::Response) -> T,
    R: Request + Clone,
{
    type Output = T;

    fn process<P>(&mut self, provider: &P) -> OperationResult<T, R>
    where
        P: ?Sized + RequestProvider<R>,
    {
        match mem::replace(self, Self::Poisoned) {
            Self::Requesting { req, cb } => match provider.request(&req) {
                Poll::Ready(o) => OperationResult::Output((cb)(o)),
                Poll::Pending => {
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

/// An operation that makes a request and applies a closure to transform the response
pub fn apply<R, F, T>(req: R, cb: F) -> Apply<R, F>
where
    R: Request + Clone,
    F: FnOnce(&R::Response) -> T,
{
    Apply::Requesting { req, cb }
}

/// Standard request type for operations that process variable-length u8 slices at a known offset
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DataRequest {
    /// Absolute offset of the requested data
    pub offset: u64,
    /// Minimum length required for processing to proceed
    pub min_len: usize,
}

impl Request for DataRequest {
    type Response = [u8];
}
