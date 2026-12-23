use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{1}{W}")), "Evoke {1}{W}")],
    abilities: &[
        evoke::sacrifice_trigger("When Vesperlark enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(
            THIS_LEAVES,
            effects::return_first_target_to_battlefield,
            "When this creature leaves the battlefield, return target creature card with power 1 or less from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_POWER_1_OR_LESS_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::VESPERLARK
};
