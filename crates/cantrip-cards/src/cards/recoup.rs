use cantrip_api::*;
use cantrip_mechanics::{flashback, grant_flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SORCERY_CARD_IN_YOUR_GRAVEYARD], grant_flashback),
    ways: &[flashback::way(cost("{3}{R}"), "Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::RECOUP
};
