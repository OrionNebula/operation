use core::task::Poll;

use crate::{RequestProvider, request::DataRequest};

pub enum BufferProvider<B> {
    Empty,
    Satisfied { offset: u64, buffer: B },
}

impl<B> RequestProvider<DataRequest> for BufferProvider<B>
where
    B: AsRef<[u8]>,
{
    fn request<'a>(&'a self, request: &DataRequest) -> Poll<&'a [u8]> {
        match self {
            Self::Empty => Poll::Pending,
            Self::Satisfied { offset, buffer } => {
                if let Some(buf) = request
                    .offset
                    .checked_sub(*offset)
                    .and_then(|offset| offset.try_into().ok())
                    .and_then(|offset| buffer.as_ref().get(offset..))
                    .filter(|&buf| buf.len() >= request.min_len)
                {
                    Poll::Ready(buf)
                } else {
                    Poll::Pending
                }
            }
        }
    }
}

#[cfg(feature = "std")]
pub mod std_io {
    use std::{io, iter};

    use crate::{
        Operation, OperationIter, OperationResult,
        request::{DataRequest, provider::BufferProvider},
    };

    /// Execute an Operation, using an std::io::BufRead to satisfy DataRequests
    pub fn execute<R, O>(read: &mut R, mut op: O) -> io::Result<O::Output>
    where
        R: io::BufRead + io::Seek,
        O: Operation<DataRequest>,
    {
        let mut current_offset = read.stream_position()?;

        loop {
            let provider = BufferProvider::<&[u8]>::Satisfied {
                offset: current_offset,
                buffer: read.fill_buf()?,
            };
            match op.process(&provider) {
                OperationResult::Output(output) => return Ok(output),
                OperationResult::Request(DataRequest { offset, min_len }) => {
                    read.seek(io::SeekFrom::Start(offset))?;
                    current_offset = offset;
                    continue;
                }
            }
        }
    }

    /// Execute an OperationIter, using an std::io::BufRead to satisfy DataRequests
    pub fn execute_iter<R, O>(read: &mut R, mut op: O) -> impl Iterator<Item = io::Result<O::Item>>
    where
        R: io::BufRead + io::Seek,
        O: OperationIter<DataRequest>,
    {
        let mut current_offset = None;
        iter::from_fn(move || {
            let current_offset = match &mut current_offset {
                Some(offset) => offset,
                None => current_offset.insert(match read.stream_position() {
                    Ok(offset) => offset,
                    Err(err) => return Some(Err(err)),
                }),
            };
            loop {
                let buffer = match read.fill_buf() {
                    Ok(buffer) => buffer,
                    Err(err) => return Some(Err(err)),
                };
                let provider = BufferProvider::<&[u8]>::Satisfied {
                    offset: *current_offset,
                    buffer,
                };
                match op.process_next(&provider) {
                    OperationResult::Output(output) => return output.map(Ok),
                    OperationResult::Request(DataRequest { offset, min_len }) => {
                        *current_offset = match read.seek(io::SeekFrom::Start(offset)) {
                            Ok(offset) => offset,
                            Err(err) => return Some(Err(err)),
                        };
                        continue;
                    }
                }
            }
        })
    }
}

#[cfg(feature = "embedded-io")]
pub mod embedded_io {
    use core::iter;

    use embedded_io as io;

    use crate::{
        Operation, OperationIter, OperationResult,
        request::{DataRequest, provider::BufferProvider},
    };

    /// Execute an Operation, using an embedded_io::BufRead to satisfy DataRequests
    pub fn execute<R, O>(read: &mut R, mut op: O) -> Result<O::Output, R::Error>
    where
        R: io::BufRead + io::Seek,
        O: Operation<DataRequest>,
    {
        let mut current_offset = read.seek(io::SeekFrom::Current(0))?;

        loop {
            let provider = BufferProvider::<&[u8]>::Satisfied {
                offset: current_offset,
                buffer: read.fill_buf()?,
            };
            match op.process(&provider) {
                OperationResult::Output(output) => return Ok(output),
                OperationResult::Request(DataRequest { offset, min_len }) => {
                    read.seek(io::SeekFrom::Start(offset))?;
                    current_offset = offset;
                    continue;
                }
            }
        }
    }

    /// Execute an OperationIter, using an embedded_io::BufRead to satisfy DataRequests
    pub fn execute_iter<R, O>(
        read: &mut R,
        mut op: O,
    ) -> impl Iterator<Item = Result<O::Item, R::Error>>
    where
        R: io::BufRead + io::Seek,
        O: OperationIter<DataRequest>,
    {
        let mut current_offset = None;
        iter::from_fn(move || {
            let current_offset = match &mut current_offset {
                Some(offset) => offset,
                None => current_offset.insert(match read.seek(io::SeekFrom::Current(0)) {
                    Ok(offset) => offset,
                    Err(err) => return Some(Err(err)),
                }),
            };
            loop {
                let buffer = match read.fill_buf() {
                    Ok(buffer) => buffer,
                    Err(err) => return Some(Err(err)),
                };
                let provider = BufferProvider::<&[u8]>::Satisfied {
                    offset: *current_offset,
                    buffer,
                };
                match op.process_next(&provider) {
                    OperationResult::Output(output) => return output.map(Ok),
                    OperationResult::Request(DataRequest { offset, min_len }) => {
                        *current_offset = match read.seek(io::SeekFrom::Start(offset)) {
                            Ok(offset) => offset,
                            Err(err) => return Some(Err(err)),
                        };
                        continue;
                    }
                }
            }
        })
    }
}

#[cfg(feature = "embedded-io-async")]
pub mod embedded_io_async {
    use embedded_io_async as io;
    use futures::{Stream, stream};

    use crate::{
        Operation, OperationIter, OperationResult,
        request::{DataRequest, provider::BufferProvider},
    };

    /// Execute an Operation, using an embedded_io_async::BufRead to satisfy DataRequests
    pub async fn execute<R, O>(read: &mut R, mut op: O) -> Result<O::Output, R::Error>
    where
        R: io::BufRead + io::Seek,
        O: Operation<DataRequest>,
    {
        let mut current_offset = read.seek(io::SeekFrom::Current(0)).await?;

        loop {
            let provider = BufferProvider::<&[u8]>::Satisfied {
                offset: current_offset,
                buffer: read.fill_buf().await?,
            };
            match op.process(&provider) {
                OperationResult::Output(output) => return Ok(output),
                OperationResult::Request(DataRequest { offset, min_len }) => {
                    current_offset = read.seek(io::SeekFrom::Start(offset)).await?;
                    continue;
                }
            }
        }
    }

    /// Execute an OperationIter, using an embedded_io_async::BufRead to satisfy DataRequests
    pub fn execute_iter<R, O>(read: &mut R, op: O) -> impl Stream<Item = Result<O::Item, R::Error>>
    where
        R: io::BufRead + io::Seek,
        O: OperationIter<DataRequest>,
    {
        stream::try_unfold(
            (read, op, None),
            |(read, mut op, mut current_offset)| async move {
                let current_offset = match &mut current_offset {
                    Some(offset) => offset,
                    None => current_offset.insert(read.seek(io::SeekFrom::Current(0)).await?),
                };
                loop {
                    let buffer = read.fill_buf().await?;
                    let provider = BufferProvider::<&[u8]>::Satisfied {
                        offset: *current_offset,
                        buffer,
                    };
                    match op.process_next(&provider) {
                        OperationResult::Output(output) => {
                            return Ok(
                                output.map(|output| (output, (read, op, Some(*current_offset))))
                            );
                        }
                        OperationResult::Request(DataRequest { offset, min_len }) => {
                            *current_offset = read.seek(io::SeekFrom::Start(offset)).await?;
                            continue;
                        }
                    }
                }
            },
        )
    }
}

#[cfg(feature = "tokio")]
pub mod tokio {
    use core::pin::Pin;

    use futures::{Stream, stream};
    use tokio::io::{self, AsyncBufReadExt, AsyncSeekExt};

    use crate::{
        Operation, OperationIter, OperationResult,
        request::{DataRequest, provider::BufferProvider},
    };

    /// Execute an Operation, using a tokio::io::AsyncBufRead to satisfy DataRequests
    pub async fn execute<R, O>(mut read: Pin<&mut R>, mut op: O) -> io::Result<O::Output>
    where
        R: io::AsyncBufRead + io::AsyncSeek,
        O: Operation<DataRequest>,
    {
        let mut current_offset = read.seek(io::SeekFrom::Current(0)).await?;

        loop {
            let provider = BufferProvider::<&[u8]>::Satisfied {
                offset: current_offset,
                buffer: read.fill_buf().await?,
            };
            match op.process(&provider) {
                OperationResult::Output(output) => return Ok(output),
                OperationResult::Request(DataRequest { offset, min_len }) => {
                    current_offset = read.seek(io::SeekFrom::Start(offset)).await?;
                    continue;
                }
            }
        }
    }

    /// Execute an OperationIter, using a tokio::io::AsyncBufRead to satisfy DataRequests
    pub fn execute_iter<R, O>(read: Pin<&mut R>, op: O) -> impl Stream<Item = io::Result<O::Item>>
    where
        R: io::AsyncBufRead + io::AsyncSeek,
        O: OperationIter<DataRequest>,
    {
        stream::try_unfold(
            (read, op, None),
            |(mut read, mut op, mut current_offset)| async move {
                let current_offset = match &mut current_offset {
                    Some(offset) => offset,
                    None => current_offset.insert(read.seek(io::SeekFrom::Current(0)).await?),
                };
                loop {
                    let buffer = read.fill_buf().await?;
                    let provider = BufferProvider::<&[u8]>::Satisfied {
                        offset: *current_offset,
                        buffer,
                    };
                    match op.process_next(&provider) {
                        OperationResult::Output(output) => {
                            return Ok(
                                output.map(|output| (output, (read, op, Some(*current_offset))))
                            );
                        }
                        OperationResult::Request(DataRequest { offset, min_len }) => {
                            *current_offset = read.seek(io::SeekFrom::Start(offset)).await?;
                            continue;
                        }
                    }
                }
            },
        )
    }
}
