use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{5}{W}")), "Evoke {5}{W}")],
    abilities: &[
        evoke::sacrifice_trigger("When Reveillark enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(
            THIS_LEAVES,
            effects::return_targets_to_battlefield,
            "When this creature leaves the battlefield, return up to two target creature cards with power 2 or less from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_POWER_2_OR_LESS_IN_YOUR_GRAVEYARD.between(0, 2)]),
    ],
    ..oracle::REVEILLARK
};
