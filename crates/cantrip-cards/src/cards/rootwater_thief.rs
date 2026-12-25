use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const PAY_ASK: Question = Question::new("PayCost", "pay {cost} to search that player's library?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, search that player's library for a card and exile it, then the player shuffles" (CR 118.12, 701.23a,
/// 608.2d): the trigger's subject is the player it hit, read as it triggered. The controller decides and pays; a declined payment
/// searches nothing, and nothing is shuffled. A paid search that finds nothing still shuffles.
fn pay_to_search_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY_ASK)? {
        let found = library::search(g, item.controller, that, item.object, SearchDestination::Exile, select::CARD)?;
        g.exile_all(&found);
        g.shuffle(that);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}"), this_gains_flying, "{U}: This creature gains flying until end of turn."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            pay_to_search_and_exile,
            "Whenever this creature deals combat damage to a player, you may pay {2}. If you do, search that player's library for a card and exile it, then the player shuffles.",
        ),
    ],
    ..oracle::ROOTWATER_THIEF
};
