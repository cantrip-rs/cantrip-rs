use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 3>,
        "Delirium \u{2014} At the beginning of your upkeep, if there are four or more card types among cards in your graveyard, put three +1/+1 counters on this creature.",
    )
    .condition(you_have_delirium)],
    ..oracle::SOUL_SWALLOWER
};
