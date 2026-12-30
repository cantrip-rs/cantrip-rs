use cantrip_api::*;
use cantrip_mechanics::{choose, each_of_players_sacrifices, select};
use cantrip_oracle as oracle;

/// "Return a creature card from [`player`'s] graveyard to the battlefield": theirs to choose as it is done, not a target.
fn returns_a_creature_card(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<(), Suspend> {
    let graveyard = g.state().graveyard_cards(player).collect();
    let one = select::creature_cards(select::as_many_as_can(1));
    for card in choose::select(g, player, item.object, Purpose::PutOntoBattlefield, graveyard, one)? {
        g.put_onto_battlefield(card, player, false)?;
    }
    Ok(())
}

/// Two choices of an opponent, each made as its part is done, so they may differ (the ruling). The sacrifices are one event (CR
/// 101.4) and the cards are drawn in turn order (CR 121.2b); the second part's returns are one after the other.
fn offering(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(first) = choose::an_opponent(g, you, item.object, "sacrifices a creature, as you do", 0)? else { return Ok(()) };
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == you || p == first).collect();
    let sacrificed = each_of_players_sacrifices(g, &players, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    g.end_sentence();
    for player in players {
        if sacrificed.iter().any(|&(who, _)| who == player) {
            g.draw(player, 2);
        }
    }
    g.end_sentence();
    let second = choose::an_opponent(g, you, item.object, "returns a creature card from their graveyard to the battlefield, after you do", 0)?;
    g.end_sentence();
    returns_a_creature_card(g, item, you)?;
    g.end_sentence();
    match second {
        Some(second) => returns_a_creature_card(g, item, second),
        None => Ok(()),
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], offering), ..oracle::INFERNAL_OFFERING };
