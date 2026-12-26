use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_player_mills::<5>),
    ways: &[flashback::way(cost("{7}{U}"), "Flashback {7}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::CHILL_OF_FOREBODING
};
