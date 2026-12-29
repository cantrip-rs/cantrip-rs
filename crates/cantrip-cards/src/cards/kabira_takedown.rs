use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{T}: Add {W}." (CR 605.1a): Kabira Plateau, the back face played as a land
/// (CR 712.9).
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    ..oracle::KABIRA_PLATEAU
};

/// "Kabira Takedown deals damage equal to the number of creatures you control to target creature or planeswalker."
/// (CR 120.3, 608.2h): the creatures counted as it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::damage_first_target_by_creatures_you_control),
    back: Some(&BACK),
    ..oracle::KABIRA_TAKEDOWN
};
