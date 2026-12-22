use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_goblins::<1>, "When this creature enters, create a 1/1 red Goblin creature token."),
    ],
    ..oracle::GOBLIN_INSTIGATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
