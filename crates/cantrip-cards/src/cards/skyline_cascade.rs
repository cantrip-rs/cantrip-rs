use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d), "When this land enters, target creature an opponent controls doesn't untap during its
/// controller's next untap step." (CR 502.3, 611.2a) and "{T}: Add {U}."
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::target_doesnt_untap_during_its_controllers_next_untap_step,
            "When this land enters, target creature an opponent controls doesn't untap during its controller's next untap step.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
    ],
    ..oracle::SKYLINE_CASCADE
};
