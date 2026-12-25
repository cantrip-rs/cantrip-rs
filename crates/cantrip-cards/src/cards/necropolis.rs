use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        exile_from_graveyard_of(1, filters::creature),
        effects::exiled_cards_mana_value_counters_on_self::<{ CounterKind::Plus0Plus1 as usize }>,
        "Exile a creature card from your graveyard: Put X +0/+1 counters on this creature, where X is the exiled card's mana value.",
    )],
    ..oracle::NECROPOLIS
};
