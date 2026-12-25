use cantrip_api::*;
use cantrip_mechanics::{TAP_ANOTHER_UNTAPPED_CREATURE, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(TAP).and(TAP_ANOTHER_UNTAPPED_CREATURE), effects::venture_into_the_dungeon, "{3}, {T}, Tap another untapped creature you control: Venture into the dungeon. Activate only as a sorcery.").sorcery_speed()],
    ..oracle::RANGERS_HAWK
};
