use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        cost("{2}, {T}"),
        add_by(mana::add_for_each_subtype_you_control::<{ Mana::B as u8 }, { lands::sub(Subtype::Swamp) }>),
        "{2}, {T}: Add {B} for each Swamp you control.",
    )],
    ..oracle::MAGUS_OF_THE_COFFERS
};
