use cantrip_api::*;
use cantrip_mechanics::{evoke, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{3}{W}")), "Evoke {3}{W}")],
    abilities: &[
        evoke::sacrifice_trigger("When Soul of Migration enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, tokens::create_birds::<2>, "When this creature enters, create two 1/1 white Bird creature tokens with flying."),
    ],
    ..oracle::SOUL_OF_MIGRATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
