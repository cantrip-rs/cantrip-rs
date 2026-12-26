use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::damage_each_creature_without_flying_and_each_player(g, item, 1)),
    ways: &[flashback::way(cost("{1}{R}"), "Flashback {1}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::VOLCANIC_SPRAY
};
