use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

const PAY_WW: Question = Question::new("Pay", "pay {cost} to return this card to the battlefield?", "", "Pay {cost}", "Don't pay");

/// "You may pay {W}{W}. If you do, return this card to the battlefield under your control" (CR 118.12, 110.2a): the player who
/// controlled the creature as it died pays, and the card it became returns under their control, whoever owns it. A card that has left
/// the graveyard by then is another object and stays where it is (CR 400.7).
fn pay_ww_to_return_this_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{W}{W}"), &PAY_WW)? {
        effects::return_what_it_became_under(g, item.object, item.controller, &[])?;
    }
    Ok(())
}

/// The ability is judged as the creature last existed (CR 603.10a): seven cards must be in the graveyard just before it dies, and the
/// Hero itself is not one of them.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_DIES,
        pay_ww_to_return_this_card,
        "When this creature dies, you may pay {W}{W}. If you do, return this card to the battlefield under your control.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        grant_delayed_ability,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature has \"When this creature dies, you may pay {W}{W}. If you do, return this card to the battlefield under your control.\"",
    )],
    ..oracle::REBORN_HERO
};
