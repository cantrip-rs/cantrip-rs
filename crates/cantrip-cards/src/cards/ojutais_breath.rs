use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Tap target creature. It doesn't untap during its controller's next untap step." (CR 701.26a, 502.3, 611.2a). "Its controller" is whoever
/// controls it as that untap step comes. With the target gone, nothing happens (CR 608.2b).
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_and_keep_tapped),
    rebound: true,
    ..oracle::OJUTAIS_BREATH
};
