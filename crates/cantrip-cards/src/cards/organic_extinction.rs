use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all nonartifact creatures." Improvise is the core's, from the card's characteristics (CR 702.126a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_creatures_not_of_type::<{ CardType::Artifact as u8 }>),
    ..oracle::ORGANIC_EXTINCTION
};
