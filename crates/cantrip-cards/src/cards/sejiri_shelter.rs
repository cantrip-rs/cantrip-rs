use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// Sejiri Glacier, the back face: a land that enters tapped (CR 614.1d) and taps for {W}.
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::SEJIRI_GLACIER
};

/// "Target creature you control gains protection from the color of your choice until end of turn." (CR 702.16a, 611.2a): the color
/// is chosen as the spell resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL],
        effects::target_creature_you_control_gains_protection_from_chosen_color,
    ),
    back: Some(&BACK),
    ..oracle::SEJIRI_SHELTER
};
