use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{1}{R}")), "Evoke {1}{R}")],
    abilities: &[
        evoke::sacrifice_trigger("When Glarewielder enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(
            THIS_ENTERS,
            effects::each_target_cant_block_this_turn,
            "When this creature enters, up to two target creatures can't block this turn.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
    ],
    ..oracle::GLAREWIELDER
};
