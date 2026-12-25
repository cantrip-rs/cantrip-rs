use cantrip_api::*;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::return_opponents_creatures_with_toughness_up_to_your_islands),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}{U}")),
    ..oracle::SPECTRAL_DELUGE
};
