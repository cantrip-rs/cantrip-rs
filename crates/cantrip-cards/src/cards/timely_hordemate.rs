use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        effects::return_first_target_to_battlefield,
        "Raid \u{2014} When this creature enters, if you attacked this turn, return target creature card with mana value 2 or less from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::TIMELY_HORDEMATE
};
