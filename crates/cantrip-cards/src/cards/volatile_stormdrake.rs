use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Volatile Stormdrake", "pay {cost}, or sacrifice the creature?", "", "Pay {cost}", "Sacrifice it");

/// "Exchange control of this creature and target creature an opponent controls. If you do, you get {E}{E}{E}{E}, then sacrifice
/// that creature unless you pay an amount of {E} equal to its mana value." The energy just gotten may pay (CR 118.12a, 107.14); with
/// no exchange, nothing more happens.
fn exchange_then_pay_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if exchange::this_for_target(g, item) {
        g.change_energy(item.controller, 4);
        let energy = g.mana_value(creature);
        if !g.may_pay(g.item_asker(item, item.controller), creature, Cost::pay_energy(energy), &PAY)? {
            g.sacrifice(item.controller, &[creature]);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Oracle data reads "hexproof from ..." as hexproof.
    keywords: Keywords::of(&[Keyword::Flying]),
    hexproof_from: HexproofFrom::ABILITIES,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exchange_then_pay_or_sacrifice,
        "When this creature enters, exchange control of this creature and target creature an opponent controls. If you do, you get {E}{E}{E}{E}, then sacrifice that creature unless you pay an amount of {E} equal to its mana value.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::VOLATILE_STORMDRAKE
};
