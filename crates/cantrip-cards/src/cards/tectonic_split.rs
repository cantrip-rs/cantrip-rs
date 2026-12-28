use cantrip_api::*;
use cantrip_mechanics::{statics, targets::filters};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice half the lands you control, rounded up." (CR 107.1a, 601.2f, 701.21a): how
/// many is worked out as the total cost is locked in, so nothing a mana ability does while paying (CR 601.2g) changes it; which
/// ones is chosen as they are sacrificed (CR 601.2h). No lands, no cost.
fn sacrifice_half_your_lands(q: &dyn Query, caster: &Asker, _: &[Target]) -> Cost {
    let lands = q.permanents_of(caster.controller).into_iter().filter(|&id| filters::land(q, caster, id)).count();
    match lands.div_ceil(2) as u32 {
        0 => Cost::NONE,
        half => sacrifice(half, filters::land),
    }
}

pub static CARD: CardDef = CardDef {
    cost_of_targets: Some(sacrifice_half_your_lands),
    // "Lands you control have ..." (CR 613.1f, layer 6).
    delayed: &[mana_ability(TAP, add_any_color(3), "{T}: Add three mana of any one color.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_lands,
        statics::grant_delayed_ability,
        "Lands you control have \"{T}: Add three mana of any one color.\"",
    )],
    ..oracle::TECTONIC_SPLIT
};
