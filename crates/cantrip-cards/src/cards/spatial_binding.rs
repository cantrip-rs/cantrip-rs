use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Until your next upkeep, target permanent can't phase out." (CR 611.2a, 101.2, 702.26a): neither in its controller's untap step nor by
/// an effect, until the next upkeep of the player who activated this, whatever becomes of this enchantment.
fn target_cant_phase_out_until_your_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let until = Duration::UntilNextStepOf { step: Step::Upkeep, player: Some(item.controller) };
    g.add_effect(item.object, permanent, EffectKind::CantPhaseOut, until);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        life(1),
        target_cant_phase_out_until_your_next_upkeep,
        "Pay 1 life: Until your next upkeep, target permanent can't phase out.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::SPATIAL_BINDING
};
