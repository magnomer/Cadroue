use std::process::Child;
pub(super) const COURIER_CREATION_FLAG: u32 = 0x0800_0000;

pub(super) fn courier_status_read(courier_child: &mut Child) -> Option<Result<i32, String>> {
    match courier_child.try_wait() {
        Ok(Some(courier_status)) => Some(
            courier_status
                .code()
                .ok_or_else(|| "the process ended without an exit code".to_owned()),
        ),
        Ok(None) => None,
        Err(courier_failure) => Some(Err(format!(
            "the process state could not be read: {courier_failure}"
        ))),
    }
}

pub(super) fn courier_child_stop(courier_child: &mut Child) -> Option<String> {
    let mut courier_cleanup: Vec<String> = Vec::new();
    if let Err(courier_failure) = courier_child.kill()
        && !matches!(courier_child.try_wait(), Ok(Some(_)))
    {
        courier_cleanup.push(format!(
            "the process could not be killed: {courier_failure}"
        ));
    }
    if let Err(courier_failure) = courier_child.wait() {
        courier_cleanup.push(format!(
            "the process could not be reaped: {courier_failure}"
        ));
    }
    (!courier_cleanup.is_empty()).then(|| courier_cleanup.join("; "))
}
