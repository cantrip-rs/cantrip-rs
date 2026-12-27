use cantrip_api::*;
use cantrip_mechanics::{commander, effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::plus_one_counter_on_target_then_double),
    ways: &[flashback::way(cost("{8}{G}{G}"), "Flashback {8}{G}{G}").cost_change(commander::less_by_your_greatest_commander)],
    ..oracle::VISIONS_OF_DOMINANCE
};
