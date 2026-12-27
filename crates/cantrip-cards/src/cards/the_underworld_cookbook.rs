use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{T}").and(discard_cards(1)), tokens::create_a_food_token, "{T}, Discard a card: Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        ability(
            cost("{4}, {T}").and(SACRIFICE_THIS),
            effects::return_first_target_to_hand,
            "{4}, {T}, Sacrifice this artifact: Return target creature card from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::THE_UNDERWORLD_COOKBOOK
};
