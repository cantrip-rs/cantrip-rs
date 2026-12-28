use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When Honest Rutstein enters, return target creature card from your graveyard to your hand.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    cost_changes: &[cost_reduction::creature_spells_you_cast_cost_less::<1>],
    ..oracle::HONEST_RUTSTEIN
};
