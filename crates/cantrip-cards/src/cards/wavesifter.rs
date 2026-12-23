use cantrip_api::*;
use cantrip_mechanics::{evoke, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{G}{U}")), "Evoke {G}{U}")],
    abilities: &[
        evoke::sacrifice_trigger("When Wavesifter enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, tokens::investigate_twice, "When this creature enters, investigate twice."),
    ],
    ..oracle::WAVESIFTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
