use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Spells that target it cost {2} more to cast" (CR 601.2f): any player's spell, for this Torch among its announced targets.
/// An ability that targets it costs nothing more.
fn spells_that_target_it_cost_more(_: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    if matches!(costed, Costed::Spell(_)) && targets.contains(&Target::Object(source)) { CostDelta::more(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[spells_that_target_it_cost_more],
    // "As long as Kaervek's Torch is on the stack" (CR 113.6b).
    cost_changes_function_in: ZoneKinds::of(&[ZoneKind::Stack]),
    spell: spell(&[targets::ANY], effects::damage_first_target_x),
    ..oracle::KAERVEKS_TORCH
};
