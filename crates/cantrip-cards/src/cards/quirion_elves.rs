use cantrip_api::*;
use cantrip_mechanics::{effects, lands::TAP_FOR_THE_CHOSEN_COLOR};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}."), TAP_FOR_THE_CHOSEN_COLOR],
    ..oracle::QUIRION_ELVES
};
