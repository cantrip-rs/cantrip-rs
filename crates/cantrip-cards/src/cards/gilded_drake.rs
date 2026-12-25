use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

/// "Exchange control of this creature and up to one target creature an opponent controls. If you don't or can't make an exchange,
/// sacrifice this creature." No target chosen, an illegal one (the ability still resolves) and one that this creature's controller
/// has control of by now are all no exchange (CR 701.12a-b).
fn exchange_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !exchange::this_for_target(g, item) {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exchange_or_sacrifice,
        "When this creature enters, exchange control of this creature and up to one target creature an opponent controls. If you don't or can't make an exchange, sacrifice this creature. This ability still resolves if its target becomes illegal.",
    )
    .targets(&[up_to_one(targets::CREATURE_AN_OPPONENT_CONTROLS.filter)])
    .resolves_without_legal_targets()],
    ..oracle::GILDED_DRAKE
};
