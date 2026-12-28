use cantrip_api::*;
use cantrip_mechanics::expend::expend;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        triggered(
            expend::<8>(),
            effects::return_first_target_to_hand,
            "Whenever you expend 8, return up to one target permanent card from your graveyard to your hand. (You expend 8 as you spend your eighth total mana to cast spells during a turn.)",
        )
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD.optional()]),
    ],
    ..oracle::TRAILTRACKER_SCOUT
};
