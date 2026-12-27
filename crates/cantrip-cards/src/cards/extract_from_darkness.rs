use cantrip_api::*;
use cantrip_mechanics::{choose, library, select};
use cantrip_oracle as oracle;

/// "Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield under your control."
/// (CR 701.17a, 101.4, 608.2d): no target; the card is chosen from any graveyard as the spell resolves, the cards just milled
/// included, and one must be chosen if there is one.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::each_player_mills(g, 2);
    g.end_sentence();
    let graveyards: Vec<ObjectId> = g.state().apnap().flat_map(|p| g.state().graveyard_cards(p)).collect();
    let rule = select::creature_cards(select::as_many_as_can(1));
    if let Some(&card) = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, graveyards, rule)?.first() {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EXTRACT_FROM_DARKNESS };
