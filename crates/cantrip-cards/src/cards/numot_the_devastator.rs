use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY_TWO_RED: Question = Question::new("Pay", "pay {2}{R}?", "If you don't, no lands are destroyed", "Pay {2}{R}", "Don't pay").no_default();

/// "You may pay {2}{R}. If you do, destroy up to two target lands" (CR 118.8, 608.2c, 701.8a): the lands are chosen as the trigger goes
/// on the stack (CR 603.3d); whether to pay is asked as it resolves, and nothing is destroyed unless its controller pays.
fn pay_two_red_to_destroy_up_to_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{R}"), &PAY_TWO_RED)? {
        effects::destroy_each_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        pay_two_red_to_destroy_up_to_two_lands,
        "Whenever Numot deals combat damage to a player, you may pay {2}{R}. If you do, destroy up to two target lands.",
    )
    .targets(&[targets::LAND.between(0, 2)])],
    ..oracle::NUMOT_THE_DEVASTATOR
};
