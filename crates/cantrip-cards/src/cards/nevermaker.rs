use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{3}{U}")), "Evoke {3}{U}")],
    abilities: &[
        evoke::sacrifice_trigger("When Nevermaker enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(
            THIS_LEAVES,
            effects::put_first_target_on_top_of_library,
            "When this creature leaves the battlefield, put target nonland permanent on top of its owner's library.",
        )
        .targets(&[targets::NONLAND_PERMANENT]),
    ],
    ..oracle::NEVERMAKER
};
