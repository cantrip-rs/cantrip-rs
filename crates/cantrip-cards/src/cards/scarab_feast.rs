use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile up to three target cards from a single graveyard." (CR 115.1, 404.1, 701.13a): zero to three cards, all in one
/// graveyard, chosen as the spell is cast; the ones still there when it resolves are exiled (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD.between(0, 3).together(targets::IN_A_SINGLE_GRAVEYARD)], effects::exile_targets),
    abilities: &[triggers::cycling(mana("{B}"), "Cycling {B} ({B}, Discard this card: Draw a card.)")],
    ..oracle::SCARAB_FEAST
};
