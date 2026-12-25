use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_WITH_MANA_VALUE_1_OR_LESS_IN_YOUR_GRAVEYARD.between(0, 3)], effects::return_targets_to_battlefield),
    abilities: &[forecast::ability(
        "Forecast \u{2014} {5}{W}, Reveal this card from your hand: Return target creature card with mana value 1 or less from your graveyard to the battlefield. (Activate only during your upkeep and only once each turn.)",
        cost("{5}{W}"),
        &[targets::CREATURE_CARD_WITH_MANA_VALUE_1_OR_LESS_IN_YOUR_GRAVEYARD],
        effects::return_first_target_to_battlefield,
    )],
    ..oracle::PROCLAMATION_OF_REBIRTH
};
