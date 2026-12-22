use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets};
use cantrip_oracle as oracle;

/// "{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the number of Slivers on the battlefield." X is counted
/// as the ability resolves (CR 107.3), across both players' battlefields; Slivers are read through the granted text (CR 612.2).
fn target_sliver_gets_plus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let sliver = g.words(item.object).subtype(Subtype::Sliver);
    let x = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(sliver)).count() as i32;
    cantrip_mechanics::pump(g, item.object, creature, x, 0);
    Ok(())
}

/// "All Slivers have "{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the number of Slivers on the battlefield."
/// (CR 613.1f, layer 6): each Sliver, this one among them, has the ability as its own.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{T}"),
        target_sliver_gets_plus_x,
        "{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the number of Slivers on the battlefield.",
    )
    .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Sliver) }>)])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::has_delayed_ability::<0>,
        "All Slivers have \"{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the number of Slivers on the battlefield.\"",
    )],
    ..oracle::MAGMA_SLIVER
};
