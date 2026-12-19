use cadroue_workbench::headcount::contract::{
    HeadcountFact, HeadcountRate, HeadcountScale, HeadcountState,
};

pub(super) fn headcount_fact_convert<Value: Copy + Default>(
    headcount_fact: &HeadcountFact<Value>,
) -> (u8, Value) {
    match headcount_fact {
        HeadcountFact::HeadcountFactValue(headcount_value) => {
            (HeadcountState::HeadcountStateValue as u8, *headcount_value)
        }
        HeadcountFact::HeadcountFactMeasurement => (
            HeadcountState::HeadcountStateMeasurement as u8,
            Value::default(),
        ),
        HeadcountFact::HeadcountFactAbsence => (
            HeadcountState::HeadcountStateAbsence as u8,
            Value::default(),
        ),
    }
}

pub(super) fn headcount_scale_read(
    headcount_scale: &HeadcountFact<HeadcountScale>,
) -> (u8, i32, i32, &str) {
    match headcount_scale {
        HeadcountFact::HeadcountFactValue(HeadcountScale::HeadcountScaleMedia(
            headcount_width,
            headcount_height,
        )) => (
            HeadcountState::HeadcountStateMedia as u8,
            *headcount_width,
            *headcount_height,
            "",
        ),
        HeadcountFact::HeadcountFactValue(HeadcountScale::HeadcountScaleSetting(
            headcount_value,
        )) => (
            HeadcountState::HeadcountStateSetting as u8,
            0,
            0,
            headcount_value.as_str(),
        ),
        HeadcountFact::HeadcountFactValue(HeadcountScale::HeadcountScaleSound) => {
            (HeadcountState::HeadcountStateSound as u8, 0, 0, "")
        }
        HeadcountFact::HeadcountFactMeasurement => {
            (HeadcountState::HeadcountStateMeasurement as u8, 0, 0, "")
        }
        HeadcountFact::HeadcountFactAbsence => {
            (HeadcountState::HeadcountStateAbsence as u8, 0, 0, "")
        }
    }
}

pub(super) fn headcount_rate_read(
    headcount_rate: &HeadcountFact<HeadcountRate>,
) -> (u8, f64, &str) {
    match headcount_rate {
        HeadcountFact::HeadcountFactValue(HeadcountRate::HeadcountRateMedia(
            headcount_frequency,
        )) => (
            HeadcountState::HeadcountStateMedia as u8,
            *headcount_frequency,
            "",
        ),
        HeadcountFact::HeadcountFactValue(HeadcountRate::HeadcountRateSetting(headcount_value)) => {
            (
                HeadcountState::HeadcountStateSetting as u8,
                0.0,
                headcount_value.as_str(),
            )
        }
        HeadcountFact::HeadcountFactValue(HeadcountRate::HeadcountRateSound) => {
            (HeadcountState::HeadcountStateSound as u8, 0.0, "")
        }
        HeadcountFact::HeadcountFactMeasurement => {
            (HeadcountState::HeadcountStateMeasurement as u8, 0.0, "")
        }
        HeadcountFact::HeadcountFactAbsence => {
            (HeadcountState::HeadcountStateAbsence as u8, 0.0, "")
        }
    }
}
