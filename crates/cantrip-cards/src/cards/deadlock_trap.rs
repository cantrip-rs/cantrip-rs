use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "Tap target creature or planeswalker. Its activated abilities can't be activated this turn" (CR 701.26a, 602.5, 611.2a).
/// The tap is done as the ability resolves; the restriction is a rule about the permanent (CR 602.5) that lasts to the cleanup step
/// of this turn. Nothing happens if the target is no longer legal (CR 608.2b), so the energy paid for the cost is simply spent.
fn tap_and_stop_its_activations(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(permanent);
    g.add_effect(item.object, permanent, EffectKind::CantActivateAbilities, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This artifact enters tapped" (CR 614.1d).
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this artifact enters, you get {E}{E} (two energy counters)."),
        ability(
            TAP.and(Cost::pay_energy(1)),
            tap_and_stop_its_activations,
            "{T}, Pay {E}: Tap target creature or planeswalker. Its activated abilities can't be activated this turn.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER]),
    ],
    ..oracle::DEADLOCK_TRAP
};
