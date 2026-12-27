use cantrip_api::*;
use cantrip_mechanics::{choose, crew::crew, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target player's graveyard." (CR 406.2): every card in it, in one move, each exiled with this Vehicle (CR 607.2a).
fn exile_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "You may put a creature card exiled with this Vehicle onto the battlefield under your control." (CR 603.5, 607.2a): none
/// chosen puts nothing. A Ship that left and came back is a new object, with none of the old one's cards (CR 400.7, its ruling).
fn may_put_an_exiled_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let linked = g.linked(item);
    let eligible: Vec<ObjectId> = g.exiled_with(linked).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if eligible.is_empty() {
        return Ok(());
    }
    if let Some(&card) = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, eligible, select::creature_cards(select::up_to(1)))?.first() {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_their_graveyard, "When this Vehicle enters, exile target player's graveyard.")
            .targets(&[targets::PLAYER]),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_put_an_exiled_creature_card,
            "Whenever this Vehicle deals combat damage to a player, you may put a creature card exiled with this Vehicle onto the battlefield under your control.",
        ),
        crew(3, "Crew 3"),
    ],
    ..oracle::NAUTILOID_SHIP
};
