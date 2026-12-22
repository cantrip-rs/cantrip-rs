use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}{B}{B}"),
            effects::return_each_target_to_hand,
            "{3}{B}{B}: Return up to three target creature cards from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 3)]),
        ability(
            cost("{3}{B}{B}").and(EXILE_THIS),
            effects::return_each_target_to_hand,
            "{3}{B}{B}, Exile this card from your graveyard: Return up to three target creature cards from your graveyard to your hand.",
        )
        .from(ZoneKind::Graveyard)
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 3)]),
    ],
    ..oracle::SOUL_OF_INNISTRAD
};
