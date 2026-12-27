use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "When this land enters, target creature you control gains protection from the color of
/// your choice until end of turn." (CR 603.1, 702.16a): the trigger targets a creature you control and the color is chosen as it
/// resolves. The {T}: Add {W} ability is printed on the land, which has no land types of its own.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_you_control_gains_protection_from_chosen_color,
            "When this land enters, target creature you control gains protection from the color of your choice until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::SEJIRI_STEPPE
};
