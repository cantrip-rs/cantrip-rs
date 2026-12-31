use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE};
use cantrip_oracle as oracle;

const PAY_TWO_OR_GAIN_TWO: Question = Question::new("Pay", "pay {2}?", "If you don't, you gain 2 life", "Pay {2}", "Don't pay").no_default();

/// "You gain 2 life unless that creature's controller pays {2}" (CR 118.12, 608.2d): the creature dealt combat damage is the
/// subject, and its controller alone decides whether to pay; only if they don't do you gain the life. The creature may already
/// have died in the combat damage, so its controller is the last one it had (CR 608.2h) and the trigger still resolves.
fn gain_two_life_unless_that_creatures_controller_pays_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let payer = g.controller(creature);
    if !g.may_pay(g.item_asker(item, payer), item.object, cost("{2}"), &PAY_TWO_OR_GAIN_TWO)? {
        effects::gain_life(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        gain_two_life_unless_that_creatures_controller_pays_two,
        "Whenever this creature deals combat damage to a creature, you gain 2 life unless that creature's controller pays {2}.",
    )],
    ..oracle::SOUL_CHARMER
};
