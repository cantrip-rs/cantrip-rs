use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_mill_a_card,
            "At the beginning of your upkeep, you may mill a card.",
        ),
        ability(
            cost("{2}{G}").and(SACRIFICE_THIS),
            effects::return_each_target_to_hand,
            "Delirium \u{2014} {2}{G}, Sacrifice this enchantment: Return up to one target creature card and up to one target land card from your graveyard to your hand. Activate only if there are four or more card types among cards in your graveyard.",
        )
        .targets(&[
            targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional(),
            targets::LAND_CARD_IN_YOUR_GRAVEYARD.optional(),
        ])
        .condition(you_have_delirium),
    ],
    ..oracle::CROP_SIGIL
};
