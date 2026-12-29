use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToReanimate", "pay {cost} to put {subject} onto the battlefield under your control?", "", "Pay {cost}", "Don't pay");

/// "you may pay {2}{B}. If you do, put target creature card from a graveyard onto the battlefield under your control." (CR
/// 118.12, 603.3d, 608.2b): the target is chosen as the ability is put on the stack and the payment as it resolves (the ruling);
/// with the target illegal the ability doesn't resolve, so nothing is paid.
fn pay_to_reanimate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), card, cost("{2}{B}"), &PAY)? {
        effects::return_first_target_to_battlefield(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        pay_to_reanimate,
        "Whenever Teneb deals combat damage to a player, you may pay {2}{B}. If you do, put target creature card from a graveyard onto the battlefield under your control.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::TENEB_THE_HARVESTER
};
