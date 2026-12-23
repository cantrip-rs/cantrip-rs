use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target creature you control gets +1/+0 and gains flying until end of turn. Destroy that creature at the beginning of the next end step." (CR 608.2, 611.2a).
fn lift(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_gets_and_gains_flying::<1, 0>(g, item)?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &[creature]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, lift, "{T}: Target creature you control gets +1/+0 and gains flying until end of turn. Destroy that creature at the beginning of the next end step.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    delayed: &[delayed_trigger(delayed::destroy_carried, "Destroy that creature at the beginning of the next end step.")],
    ..oracle::MOGG_CANNON
};
