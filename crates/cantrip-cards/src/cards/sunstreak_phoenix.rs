use cantrip_api::*;
use cantrip_mechanics::day_night;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_oracle as oracle;

static RETURN: Question =
    Question::new("ReturnToBattlefield", "pay {cost} to return {subject} from your graveyard to the battlefield tapped?", "", "Pay {cost}", "Leave it");

/// "You may pay {1}{R}. If you do, return this card from your graveyard to the battlefield tapped." (CR 118.12, 400.7): as
/// `effects::may_pay_to_return_this_to_the_battlefield`, but tapped. Once the card is no longer the object that triggered, nothing is asked.
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) && g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{R}"), &RETURN)? {
        g.put_onto_battlefield_with_counters(item.object, item.controller, true, &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        pay_to_return,
        "Whenever day becomes night or night becomes day, you may pay {1}{R}. If you do, return this card from your graveyard to the battlefield tapped.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::SUNSTREAK_PHOENIX
};
