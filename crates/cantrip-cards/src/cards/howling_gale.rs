use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::deals_to_each_creature_with_flying_and_each_player::<1>),
    ways: &[flashback::way(cost("{1}{G}"), "Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::HOWLING_GALE
};
