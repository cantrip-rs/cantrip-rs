use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_creatures_not_of_type::<{ CardType::Artifact as u8 }>),
    ..oracle::THEIR_NAME_IS_DEATH
};
