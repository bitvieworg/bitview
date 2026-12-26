use bitview_error::{Error, Result};
use bitview_rpc::ConnectArgs;

pub fn parse(raw: Vec<String>) -> Result<ConnectArgs> {
    let mut connect = ConnectArgs::default();
    let mut iter = raw.into_iter();
    while let Some(a) = iter.next() {
        let flag = a
            .strip_prefix("--")
            .ok_or_else(|| Error::Parse(format!("unexpected arg: '{a}'")))?;
        connect.read_flag(flag, &mut iter)?;
    }
    Ok(connect)
}
