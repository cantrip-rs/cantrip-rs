use cantrip_api::*;
use cantrip_mechanics::{echo, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{4}{R}{R}"), "Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS_OR_DIES, tokens::create_goblins::<2>, "When this creature enters or dies, create two 1/1 red Goblin creature tokens."),
    ],
    ..oracle::GOBLIN_MARSHAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
