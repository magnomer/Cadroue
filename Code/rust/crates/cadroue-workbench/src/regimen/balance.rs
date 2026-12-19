use super::capability::regimen_action_check;
use super::contract::{
    REGIMEN_BALANCE_GAIN, REGIMEN_BALANCE_SATURATION, REGIMEN_SAMPLE_MINIMUM, RegimenBalance,
    RegimenBalanceAction, RegimenBalanceMethod, RegimenRefusal, RegimenSection, RegimenVerdict,
};
use super::course::{
    regimen_guard_check, regimen_parity_create, regimen_refusal_create, regimen_revision_create,
    regimen_value_clamp,
};
use super::session::{RegimenTab, regimen_retention_sync};

pub(super) fn regimen_balance_apply(
    regimen_tab: &mut RegimenTab,
    regimen_action: RegimenBalanceAction,
) -> RegimenVerdict {
    if let Some(regimen_verdict) = regimen_guard_check(regimen_tab) {
        return regimen_verdict;
    }
    let mut regimen_balance = regimen_tab.regimen_balance;
    if let Err(regimen_verdict) = regimen_balance_update(&mut regimen_balance, regimen_action) {
        return regimen_verdict;
    }
    if !regimen_action_check(
        regimen_tab.regimen_capability,
        regimen_balance,
        regimen_action,
    ) {
        return regimen_refusal_create(RegimenRefusal::RegimenRefusalCapability);
    }
    if regimen_balance == regimen_tab.regimen_balance {
        return regimen_parity_create();
    }
    regimen_tab.regimen_balance = regimen_balance;
    regimen_retention_sync(regimen_tab, RegimenSection::RegimenSectionBalance);
    regimen_revision_create(None)
}

fn regimen_balance_update(
    regimen_balance: &mut RegimenBalance,
    regimen_action: RegimenBalanceAction,
) -> Result<(), RegimenVerdict> {
    match regimen_action {
        RegimenBalanceAction::RegimenBalanceSelection(regimen_method) => {
            regimen_balance.regimen_balance_method = regimen_method;
            if regimen_method != RegimenBalanceMethod::RegimenBalanceManual {
                regimen_balance.regimen_balance_gain = [1.0, 1.0, 1.0];
                regimen_balance.regimen_balance_sample = None;
            }
        }
        RegimenBalanceAction::RegimenBalanceSaturation(regimen_value) => {
            regimen_balance.regimen_balance_saturation =
                regimen_value_clamp(regimen_value, REGIMEN_BALANCE_SATURATION);
        }
        RegimenBalanceAction::RegimenBalanceOrigin => {
            let regimen_method = regimen_balance.regimen_balance_method;
            let regimen_activity = regimen_balance.regimen_balance_activity;
            *regimen_balance = RegimenBalance::default();
            regimen_balance.regimen_balance_method = regimen_method;
            regimen_balance.regimen_balance_activity = regimen_activity;
        }
        RegimenBalanceAction::RegimenBalancePick {
            regimen_sample,
            regimen_balance_white,
        } => {
            let [regimen_red, regimen_green, regimen_blue] = regimen_sample.map(f64::from);
            let regimen_maximum = regimen_red.max(regimen_green).max(regimen_blue);
            if regimen_maximum < REGIMEN_SAMPLE_MINIMUM {
                return Err(regimen_refusal_create(RegimenRefusal::RegimenRefusalInput));
            }
            let regimen_target = if regimen_balance_white {
                regimen_maximum
            } else {
                0.2126 * regimen_red + 0.7152 * regimen_green + 0.0722 * regimen_blue
            };
            let [regimen_minimum_gain, regimen_maximum_gain] = REGIMEN_BALANCE_GAIN;
            regimen_balance.regimen_balance_method = RegimenBalanceMethod::RegimenBalanceManual;
            regimen_balance.regimen_balance_sample = Some(regimen_sample);
            regimen_balance.regimen_balance_gain = regimen_sample.map(|regimen_channel| {
                (regimen_target * f64::from(regimen_channel).recip())
                    .clamp(regimen_minimum_gain, regimen_maximum_gain)
            });
            regimen_balance.regimen_balance_activity = true;
        }
    }
    Ok(())
}
