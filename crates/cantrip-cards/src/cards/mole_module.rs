use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "You may put a permanent card from among them" (CR 608.2d): up to one of the milled cards that is a permanent card.
const PERMANENT_CARD_FROM_MILLED: Selection = Selection::of(select::up_to(1), &[select::PERMANENT_CARD]).called("permanent");

/// "Mill four cards. You may put a permanent card from among them onto the battlefield" (CR 701.17, 701.17c, 608.2d): the cards
/// milled are the ones it may choose from, and the choice is made as the effect resolves. Choosing none, or no permanent card
/// among them, puts nothing onto the battlefield.
fn mill_four_then_may_put_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 4);
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, milled, PERMANENT_CARD_FROM_MILLED)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_by(card, item.controller, false, item.controller)?;
    }
    Ok(())
}

/// Menace (CR 702.111) is a keyword on the card. "Whenever this Vehicle deals combat damage to a player, mill four cards. You may
/// put a permanent card from among them onto the battlefield." (CR 510.2, 603.2). Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            mill_four_then_may_put_a_permanent,
            "Whenever this Vehicle deals combat damage to a player, mill four cards. You may put a permanent card from among them onto the battlefield.",
        ),
        crew(2, "Crew 2"),
    ],
    ..oracle::MOLE_MODULE
};
