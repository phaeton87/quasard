//! Byte ranges are required for OffsetMs on the Mini. Never buffer the MP3 in RAM.
use super::Error;
use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, StatusCode, header::*},
    response::{IntoResponse, Response},
};
use std::{io::SeekFrom, ops::Range};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt},
};
use tokio_util::io::ReaderStream;

fn parse(value: &str, size: u64) -> Result<Vec<Range<u64>>, StatusCode> {
    let bad = StatusCode::BAD_REQUEST;
    let unsat = StatusCode::RANGE_NOT_SATISFIABLE;
    let (unit, values) = value.split_once('=').ok_or(bad)?;
    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return Err(bad);
    }
    if values.matches(',').count() >= 100 {
        return Ok(vec![]);
    }
    let mut parts = vec![];
    for part in values.split(',') {
        let (a, b) = part.trim().split_once('-').ok_or(bad)?;
        let num = |n: &str| n.parse::<u64>().map_err(|_| bad);
        let span = if a.is_empty() {
            size.checked_sub(num(b)?).ok_or(unsat)?..size
        } else {
            num(a)?..if b.is_empty() {
                size
            } else {
                num(b)?.saturating_add(1).min(size)
            }
        };
        if span.start >= size {
            return Err(unsat);
        }
        if span.is_empty() {
            return Err(bad);
        }
        parts.push(span);
    }
    parts.sort_unstable_by_key(|r| r.start);
    let mut merged: Vec<Range<u64>> = vec![];
    for r in parts {
        if let Some(prev) = merged.last_mut()
            && prev.end >= r.start
        {
            prev.end = prev.end.max(r.end);
        } else {
            merged.push(r);
        }
    }
    Ok(merged)
}

pub async fn serve(mut file: File, headers: &HeaderMap) -> Result<Response, Error> {
    let meta = file.metadata().await?;
    let size = meta.len();
    let modified = meta.modified()?;
    let date = httpdate::fmt_http_date(modified);
    let stamp = modified
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let etag = format!("\"{stamp:x}-{size:x}\"");
    let mut reply = Response::builder()
        .header(ACCEPT_RANGES, "bytes")
        .header(LAST_MODIFIED, &date)
        .header(ETAG, &etag);
    let mut parts = vec![];
    if let Some(range) = headers.get(RANGE)
        && headers
            .get(IF_RANGE)
            .is_none_or(|v| v == &date || v == &etag)
    {
        parts = match parse(range.to_str().unwrap_or(""), size) {
            Ok(parts) => parts,
            Err(StatusCode::RANGE_NOT_SATISFIABLE) => {
                return Ok((
                    StatusCode::RANGE_NOT_SATISFIABLE,
                    [(CONTENT_RANGE, format!("bytes */{size}"))],
                    "",
                )
                    .into_response());
            }
            Err(_) => return Ok((StatusCode::BAD_REQUEST, "Malformed range").into_response()),
        };
    }
    if parts.len() <= 1 {
        let span = if let Some(r) = parts.pop() {
            reply = reply.status(StatusCode::PARTIAL_CONTENT).header(
                CONTENT_RANGE,
                format!("bytes {}-{}/{size}", r.start, r.end - 1),
            );
            r
        } else {
            0..size
        };
        file.seek(SeekFrom::Start(span.start)).await?;
        let len = span.end - span.start;
        return Ok(reply
            .header(CONTENT_LENGTH, len)
            .header(CONTENT_TYPE, "audio/mpeg")
            .body(Body::from_stream(ReaderStream::with_capacity(
                file.take(len),
                65536,
            )))
            .unwrap());
    }
    let boundary = format!("kolonka{stamp:x}");
    let end = format!("\r\n--{boundary}--\r\n");
    let mut length = end.len() as u64;
    let mut sections = vec![];
    for r in parts {
        let prefix = if sections.is_empty() { "" } else { "\r\n" };
        let head = format!(
            "{prefix}--{boundary}\r\nContent-Type: audio/mpeg\r\nContent-Range: bytes {}-{}/{size}\r\n\r\n",
            r.start,
            r.end - 1
        );
        length += head.len() as u64 + r.end - r.start;
        sections.push((head, r));
    }
    let body = async_stream::stream! {
        let mut buf=vec![0u8;65536];
        for (head,r) in sections {
            yield Ok::<_,std::io::Error>(Bytes::from(head));
            if let Err(e)=file.seek(SeekFrom::Start(r.start)).await {yield Err(e);return;}
            let mut left=r.end-r.start;
            while left>0 {
                let n=left.min(65536) as usize;
                if let Err(e)=file.read_exact(&mut buf[..n]).await {yield Err(e);return;}
                yield Ok(Bytes::copy_from_slice(&buf[..n]));
                left-=n as u64;
            }
        }
        yield Ok(Bytes::from(end));
    };
    Ok(reply
        .status(StatusCode::PARTIAL_CONTENT)
        .header(CONTENT_LENGTH, length)
        .header(
            CONTENT_TYPE,
            format!("multipart/byteranges; boundary={boundary}"),
        )
        .body(Body::from_stream(body))
        .unwrap())
}

#[test]
fn merge_and_validate() {
    assert_eq!(parse("bytes=8-9,0-2,2-4,5-6", 10).unwrap(), [0..7, 8..10]);
    assert_eq!(parse("bytes=8-", 10), parse("bytes=-2", 10));
    assert_eq!(parse("bytes=4-1", 10), Err(StatusCode::BAD_REQUEST));
    assert_eq!(
        parse("bytes=10-", 10),
        Err(StatusCode::RANGE_NOT_SATISFIABLE)
    );
    assert_eq!(
        parse("bytes=0-18446744073709551615", 10).unwrap().first(),
        Some(&(0..10))
    );
}
