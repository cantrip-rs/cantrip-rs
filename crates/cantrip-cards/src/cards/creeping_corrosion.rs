use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all artifacts." (CR 701.8a): every artifact on the battlefield, whoever controls it, destroyed at once.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_of_type::<{ CardType::Artifact as u8 }>),
    ..oracle::CREEPING_CORROSION
};
