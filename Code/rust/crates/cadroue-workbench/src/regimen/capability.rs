use super::contract::{
    RegimenBalance, RegimenBalanceAction, RegimenBalanceMethod, RegimenCapability, RegimenSection,
    RegimenVerification,
};
use super::session::RegimenTab;
use crate::roundsman::contract::{RoundsmanFeature, RoundsmanResult, RoundsmanState};

pub(super) fn regimen_capability_build(roundsman_result: RoundsmanResult) -> RegimenCapability {
    let mut regimen_capability = RegimenCapability::default();
    regimen_capability.regimen_verification = match roundsman_result {
        RoundsmanResult::RoundsmanResultAbsence => RegimenVerification::RegimenVerificationAbsence,
        RoundsmanResult::RoundsmanResultProbe => RegimenVerification::RegimenVerificationProbe,
        RoundsmanResult::RoundsmanResultDenial(roundsman_denial) => {
            RegimenVerification::RegimenVerificationDenial(roundsman_denial)
        }
        RoundsmanResult::RoundsmanResultFailure(_) => {
            RegimenVerification::RegimenVerificationFailure
        }
        RoundsmanResult::RoundsmanResultSuccess(roundsman_reading) => {
            for roundsman_row in roundsman_reading
                .roundsman_reading_finding
                .roundsman_finding_rows
            {
                if roundsman_row.roundsman_row_state != RoundsmanState::RoundsmanStateReadiness {
                    continue;
                }
                match roundsman_row.roundsman_row_feature {
                    RoundsmanFeature::RoundsmanBalance => {
                        regimen_capability.regimen_automatic_capability = true
                    }
                    RoundsmanFeature::RoundsmanBalanceManual => {
                        regimen_capability.regimen_manual_capability = true
                    }
                    RoundsmanFeature::RoundsmanCrop => {
                        regimen_capability.regimen_sample_capability = true
                    }
                    RoundsmanFeature::RoundsmanBrightness => {
                        regimen_capability.regimen_brightness_capability = true
                    }
                    RoundsmanFeature::RoundsmanContrast => {
                        regimen_capability.regimen_contrast_capability = true
                    }
                    RoundsmanFeature::RoundsmanGamma => {
                        regimen_capability.regimen_gamma_capability = true
                    }
                    RoundsmanFeature::RoundsmanSaturation => {
                        regimen_capability.regimen_saturation_capability = true
                    }
                    RoundsmanFeature::RoundsmanExposure => {
                        regimen_capability.regimen_exposure_capability = true
                    }
                    RoundsmanFeature::RoundsmanCurve => {
                        regimen_capability.regimen_curve_capability = true
                    }
                    _ => {}
                }
            }
            regimen_capability.regimen_balance_capability = regimen_capability
                .regimen_automatic_capability
                || regimen_capability.regimen_manual_capability;
            RegimenVerification::RegimenVerificationSuccess
        }
    };
    regimen_capability
}

fn regimen_balance_check(
    regimen_capability: RegimenCapability,
    regimen_balance: RegimenBalance,
) -> bool {
    if regimen_balance.regimen_balance_method == RegimenBalanceMethod::RegimenBalanceManual {
        regimen_capability.regimen_manual_capability
            && (regimen_balance.regimen_balance_saturation
                == RegimenBalance::default().regimen_balance_saturation
                || regimen_capability.regimen_saturation_capability)
    } else {
        regimen_capability.regimen_automatic_capability
    }
}

pub(super) fn regimen_action_check(
    regimen_capability: RegimenCapability,
    regimen_balance: RegimenBalance,
    regimen_action: RegimenBalanceAction,
) -> bool {
    match regimen_action {
        RegimenBalanceAction::RegimenBalanceOrigin
        | RegimenBalanceAction::RegimenBalanceSaturation(_)
            if !regimen_balance.regimen_balance_activity
                && regimen_capability.regimen_manual_capability
                && regimen_balance.regimen_balance_saturation
                    == RegimenBalance::default().regimen_balance_saturation =>
        {
            true
        }
        _ => regimen_balance_check(regimen_capability, regimen_balance),
    }
}

pub(super) fn regimen_capability_check(
    regimen_tab: &RegimenTab,
    regimen_section: RegimenSection,
) -> bool {
    let regimen_capability = regimen_tab.regimen_capability;
    match regimen_section {
        RegimenSection::RegimenSectionCrop => regimen_capability.regimen_crop_capability,
        RegimenSection::RegimenSectionSkip => true,
        RegimenSection::RegimenSectionBalance => {
            regimen_balance_check(regimen_capability, regimen_tab.regimen_balance)
        }
        RegimenSection::RegimenSectionExposure => regimen_capability.regimen_exposure_capability,
        RegimenSection::RegimenSectionBrightness => {
            regimen_capability.regimen_brightness_capability
        }
        RegimenSection::RegimenSectionContrast => regimen_capability.regimen_contrast_capability,
        RegimenSection::RegimenSectionGamma => regimen_capability.regimen_gamma_capability,
        RegimenSection::RegimenSectionSaturation => {
            regimen_capability.regimen_saturation_capability
        }
        RegimenSection::RegimenSectionCurve => regimen_capability.regimen_curve_capability,
    }
}
