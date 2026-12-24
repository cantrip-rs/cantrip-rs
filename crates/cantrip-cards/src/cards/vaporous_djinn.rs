use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Vaporous Djinn", "pay {cost}, or phase out?", "", "Pay {cost}", "Phase out");

/// "At the beginning of your upkeep, this creature phases out unless you pay {U}{U}." The controller may pay (CR 118.12a); if not,
/// it phases out (CR 702.26b), which is the shared `this_phases_out`.
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{U}{U}"), &PAY)? {
        effects::this_phases_out(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        upkeep,
        "At the beginning of your upkeep, this creature phases out unless you pay {U}{U}.",
    )],
    ..oracle::VAPOROUS_DJINN
};
