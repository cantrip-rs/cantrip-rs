use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_oracle as oracle;

const PAY_TWO_OR_DESTROY: Question = Question::new("Pay", "pay {2}?", "If you don't, destroy {subject}", "Pay {2}", "Don't pay").no_default();

/// "Destroy that creature unless its controller pays {2}" (CR 118.12, 608.2d, 701.8): the creature dealt combat damage is the
/// subject, and its controller alone decides whether to pay; only if they don't is it destroyed, so regeneration may still
/// save it (CR 701.8b). Nothing happens if the creature has already left the battlefield (CR 608.2b).
fn destroy_that_creature_unless_its_controller_pays_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    let payer = g.controller(creature);
    if !g.may_pay(g.item_asker(item, payer), item.object, cost("{2}"), &PAY_TWO_OR_DESTROY)? {
        g.destroy(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        destroy_that_creature_unless_its_controller_pays_two,
        "Whenever this creature deals combat damage to a creature, destroy that creature unless its controller pays {2}.",
    )],
    ..oracle::PLAGUE_FIEND
};
