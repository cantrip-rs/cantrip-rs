use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or creature. That permanent's controller gains control of Starke" (CR 701.8a, 608.2h, 611.2a): whoever
/// controlled the permanent as it was destroyed, or controls it still if it wasn't. With the target illegal nothing happens (CR 608.2b).
fn destroy_and_give_control_of_starke(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    destroy_target(g, item, 0);
    g.end_sentence();
    g.gain_control(item.object, item.object, controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        destroy_and_give_control_of_starke,
        "{T}: Destroy target artifact or creature. That permanent's controller gains control of Starke. (This effect lasts indefinitely.)",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE])],
    ..oracle::STARKE_OF_RATH
};
