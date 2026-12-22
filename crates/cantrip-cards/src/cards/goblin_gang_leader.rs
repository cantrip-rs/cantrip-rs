use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_goblins::<2>, "When this creature enters, create two 1/1 red Goblin creature tokens."),
    ],
    ..oracle::GOBLIN_GANG_LEADER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
