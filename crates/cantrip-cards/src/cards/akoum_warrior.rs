use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{T}: Add {R}." (CR 605.1a): Akoum Teeth, the back face played as a land (CR 712.9).
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    ..oracle::AKOUM_TEETH
};

/// The front face is a 4/5 creature with trample (its keyword comes from the JSON), and it has the back face Akoum Teeth.
pub static CARD: CardDef = CardDef { back: Some(&BACK), ..oracle::AKOUM_WARRIOR };
