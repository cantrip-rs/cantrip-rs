use cantrip_api::*;
use cantrip_mechanics::{delayed, library, metalcraft};
use cantrip_oracle as oracle;

/// "Return it to the battlefield under your control" (CR 603.7, 400.7): the creature still exiled comes back under the controller of the
/// ability that exiled it (the delayed trigger's controller), not under its owner's control as Fleeting Spirit's return does.
fn return_exiled_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|c| (c, item.controller)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}"),
        delayed::exile_this_then_return_at_next_end_step_0,
        "Metalcraft \u{2014} {U}: Exile this creature. Return it to the battlefield under your control at the beginning of the next end step. Activate only if you control three or more artifacts.",
    )
    .condition(metalcraft)],
    delayed: &[delayed_trigger(return_exiled_under_your_control, "Return it to the battlefield under your control.")],
    ..oracle::ARGENT_SPHINX
};
