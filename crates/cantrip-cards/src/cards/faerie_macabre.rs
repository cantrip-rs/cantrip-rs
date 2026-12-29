use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile up to two target cards from graveyards." (CR 115.1, 608.2b): the shared exile of the legal targets together.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(DISCARD_THIS, effects::exile_targets, "Discard this card: Exile up to two target cards from graveyards.")
        .from(ZoneKind::Hand)
        .targets(&[targets::CARD_IN_A_GRAVEYARD.between(0, 2)])],
    ..oracle::FAERIE_MACABRE
};
