use cantrip_api::*;
use cantrip_mechanics::{flashback, grant_flashback_to_each_instant_and_sorcery_card};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], grant_flashback_to_each_instant_and_sorcery_card),
    ways: &[flashback::way(cost("{4}{R}"), "Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::PAST_IN_FLAMES
};
