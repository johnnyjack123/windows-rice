//! Files and folders by name from the Windows Search index (`SystemIndex`,
//! through its OLE DB provider "Search.CollatorDSO"). Without the service
//! (switched off or missing) opening fails and there are simply no hits.
//!
//! The query text comes from `rice_core::files::sql`, which keeps user input
//! inside the `CONTAINS` string.

use crate::com::ComGuard;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Search::{
    DBACCESSOR_ROWDATA, DBBINDING, DBMEMOWNER_CLIENTOWNED, DBPARAMIO_NOTPARAM, DBPART_LENGTH, DBPART_STATUS, DBPART_VALUE,
    DBTYPE_FILETIME, DBTYPE_I4, DBTYPE_WSTR, HACCESSOR, IAccessor, ICommandText, IDBCreateCommand, IDBCreateSession,
    IDBInitialize, IRowset,
};
use windows::core::{GUID, HSTRING, IUnknown, Interface, Result};

/// The Windows Search OLE DB provider ("Search.CollatorDSO").
const CLSID_COLLATOR_DATA_SOURCE: GUID = GUID::from_u128(0x9e175b8b_f52a_11d8_b9a5_505054503030);
/// `DBGUID_DEFAULT`: the provider's own SQL dialect.
const DBGUID_DEFAULT: GUID = GUID::from_u128(0xc8b521fb_5cf3_11ce_ade5_00aa0044773d);
const DBSTATUS_S_OK: u32 = 0;
const MAX_PATH_CHARS: usize = 1024;
/// Rows fetched per `GetNextRows`.
const BATCH: usize = 16;

/// One row of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexHit {
    /// First column as the index has it, e.g. `System.ItemUrl` ("file:C:/Users/…").
    pub url: String,
    /// Second column, e.g. `System.ItemPathDisplay` (localised, `C:\Benutzer\…`); empty when unknown.
    pub display: String,
    /// `FILE_ATTRIBUTE_*` flags; 0 when unknown.
    pub attributes: u32,
    /// Last change as FILETIME ticks; 0 when unknown.
    pub modified: i64,
}

/// The row buffer the accessor writes into; laid out by `bindings`.
#[repr(C)]
struct RowBuf {
    url_status: u32,
    url_len: usize,
    url: [u16; MAX_PATH_CHARS],
    display_status: u32,
    display_len: usize,
    display: [u16; MAX_PATH_CHARS],
    attr_status: u32,
    attr: u32,
    modified_status: u32,
    modified: u64,
}

/// Runs `sql` (a `SELECT` of URL, display path, attributes and date, in this order)
/// and returns up to `limit` rows. Fails when Windows Search is off or missing.
pub fn query(sql: &str, limit: usize) -> Result<Vec<IndexHit>> {
    let _com = ComGuard::mta();
    // SAFETY: COM calls with valid arguments on a thread with COM initialised;
    // the bindings describe `RowBuf` exactly, row handles are released after
    // use and every buffer outlives the calls that write into it.
    unsafe {
        let init: IDBInitialize = CoCreateInstance(&CLSID_COLLATOR_DATA_SOURCE, None, CLSCTX_INPROC_SERVER)?;
        init.Initialize()?;
        let sessions: IDBCreateSession = init.cast()?;
        let session = sessions.CreateSession(None, &IDBCreateCommand::IID)?;
        let create: IDBCreateCommand = session.cast()?;
        let command: ICommandText = create.CreateCommand(None, &ICommandText::IID)?.cast()?;
        command.SetCommandText(&DBGUID_DEFAULT, &HSTRING::from(sql))?;
        let mut out: Option<IUnknown> = None;
        command.Execute(None, &IRowset::IID, None, None, Some(&mut out))?;
        let Some(rows) = out else {
            return Ok(Vec::new());
        };
        let rowset: IRowset = rows.cast()?;
        let accessor: IAccessor = rowset.cast()?;
        let bindings = bindings();
        let mut handle = HACCESSOR::default();
        accessor.CreateAccessor(DBACCESSOR_ROWDATA.0 as u32, bindings.len(), bindings.as_ptr(), size_of::<RowBuf>(), &mut handle, None)?;
        let mut hits = Vec::new();
        let mut buf: Box<RowBuf> = Box::new(std::mem::zeroed());
        let fetched = loop {
            let mut handles = [0usize; BATCH];
            // The binding's slice is `HROW**`: its length is the row count, and
            // its first element points at the caller's handle array.
            let mut slots = [handles.as_mut_ptr(); BATCH];
            let mut got = 0usize;
            let result = rowset.GetNextRows(0, 0, &mut got, &mut slots);
            for &row in handles.iter().take(got) {
                *buf = std::mem::zeroed();
                if rowset.GetData(row, handle, &mut *buf as *mut RowBuf as *mut _).is_ok()
                    && let Some(hit) = hit(&buf)
                {
                    hits.push(hit);
                }
            }
            if got > 0 {
                let _ = rowset.ReleaseRows(got, handles.as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            if result.is_err() || got < BATCH || hits.len() >= limit {
                break result;
            }
        };
        let _ = accessor.ReleaseAccessor(handle, None);
        // Only a failure before any row counts; the end of the rows is not one.
        if hits.is_empty() {
            fetched?;
        }
        hits.truncate(limit);
        Ok(hits)
    }
}

fn bindings() -> [DBBINDING; 4] {
    let text = |ordinal: usize, value: usize, length: usize, status: usize, chars: usize| DBBINDING {
        iOrdinal: ordinal,
        obValue: value,
        obLength: length,
        obStatus: status,
        dwPart: (DBPART_VALUE.0 | DBPART_LENGTH.0 | DBPART_STATUS.0) as u32,
        dwMemOwner: DBMEMOWNER_CLIENTOWNED.0 as u32,
        eParamIO: DBPARAMIO_NOTPARAM.0 as u32,
        cbMaxLen: chars * 2,
        wType: DBTYPE_WSTR.0 as u16,
        ..Default::default()
    };
    let fixed = |ordinal: usize, value: usize, status: usize, kind: u16, size: usize| DBBINDING {
        iOrdinal: ordinal,
        obValue: value,
        obStatus: status,
        dwPart: (DBPART_VALUE.0 | DBPART_STATUS.0) as u32,
        dwMemOwner: DBMEMOWNER_CLIENTOWNED.0 as u32,
        eParamIO: DBPARAMIO_NOTPARAM.0 as u32,
        cbMaxLen: size,
        wType: kind,
        ..Default::default()
    };
    [
        text(
            1,
            std::mem::offset_of!(RowBuf, url),
            std::mem::offset_of!(RowBuf, url_len),
            std::mem::offset_of!(RowBuf, url_status),
            MAX_PATH_CHARS,
        ),
        text(
            2,
            std::mem::offset_of!(RowBuf, display),
            std::mem::offset_of!(RowBuf, display_len),
            std::mem::offset_of!(RowBuf, display_status),
            MAX_PATH_CHARS,
        ),
        fixed(3, std::mem::offset_of!(RowBuf, attr), std::mem::offset_of!(RowBuf, attr_status), DBTYPE_I4.0 as u16, 4),
        fixed(4, std::mem::offset_of!(RowBuf, modified), std::mem::offset_of!(RowBuf, modified_status), DBTYPE_FILETIME.0 as u16, 8),
    ]
}

fn hit(buf: &RowBuf) -> Option<IndexHit> {
    // A cut-off path would open the wrong file.
    if buf.url_status != DBSTATUS_S_OK {
        return None;
    }
    let url = wide(&buf.url, buf.url_len)?;
    let display = if buf.display_status == DBSTATUS_S_OK { wide(&buf.display, buf.display_len).unwrap_or_default() } else { String::new() };
    let attributes = if buf.attr_status == DBSTATUS_S_OK { buf.attr } else { 0 };
    let modified = if buf.modified_status == DBSTATUS_S_OK { i64::try_from(buf.modified).unwrap_or(0) } else { 0 };
    Some(IndexHit { url, display, attributes, modified })
}

fn wide(buf: &[u16], length_bytes: usize) -> Option<String> {
    let chars = (length_bytes / 2).min(buf.len());
    let text = String::from_utf16(&buf[..chars]).ok()?;
    let text = text.trim_end_matches('\0');
    (!text.is_empty()).then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asks the real index (Windows Search may be off on a build machine).
    #[test]
    fn the_index_answers_or_says_why_not() {
        let Some(sql) = rice_core::files::sql("windows", 10) else {
            panic!("a query");
        };
        let started = std::time::Instant::now();
        match query(&sql, 10) {
            Ok(hits) => {
                eprintln!("{} hits in {} ms", hits.len(), started.elapsed().as_millis());
                assert!(hits.len() <= 10);
                assert!(hits.iter().all(|hit| rice_core::files::path_from_url(&hit.url).is_some()));
            }
            Err(error) => eprintln!("Windows Search not available: {error}"),
        }
    }
}
