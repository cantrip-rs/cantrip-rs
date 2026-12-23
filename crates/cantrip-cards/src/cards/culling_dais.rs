use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(sacrifice(1, targets::filters::creature)), effects::charge_counters_on_self::<1>, "{T}, Sacrifice a creature: Put a charge counter on this artifact."),
        ability(cost("{1}").and(SACRIFICE_THIS), effects::draw_for_each_counter_on_this::<{ CounterKind::Charge as usize }>, "{1}, Sacrifice this artifact: Draw a card for each charge counter on this artifact."),
    ],
    ..oracle::CULLING_DAIS
};
