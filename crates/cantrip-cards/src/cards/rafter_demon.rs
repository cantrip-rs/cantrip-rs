use cantrip_api::*;
use cantrip_mechanics::{effects::each_opponent_discards_a_card, spectacle, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[spectacle::way(mana("{3}{B}{R}"), "Spectacle {3}{B}{R}")],
    abilities: &[triggered(THIS_ENTERS, each_opponent_discards_a_card, "When this creature enters, if its spectacle cost was paid, each opponent discards a card.")
        .condition(|q, asker| spectacle::paid(q, asker.source))],
    ..oracle::RAFTER_DEMON
};
