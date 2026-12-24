use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// "Switch target creature's power and toughness until end of turn" (CR 608.2, 611.2a). The creature is this mode's own target,
/// in slot 0 (CR 700.2c), not the target of the other mode.
fn switch_target_creatures_power_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    effects::switch_power_toughness_this_turn(g, item.object, target);
    Ok(())
}

/// Each mode has its own creature target (CR 700.2c). Entwined, the -6/-0 comes first, then the switch (CR 702.42b), and a target
/// no longer legal takes only its own part with it (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::target_creature_gets::<-6, 0>, "Target creature gets -6/-0 until end of turn.").targets(&[targets::CREATURE]),
    mode(switch_target_creatures_power_toughness, "Switch target creature's power and toughness until end of turn.")
        .targets(&[targets::CREATURE]),
]);

/// "Entwine {B}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{B}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {B} (choose both)"],
    ..oracle::TWISTED_REFLECTION
};
