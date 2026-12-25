use cantrip_api::*;
use cantrip_mechanics::{choose, each_player_sacrifices, select};
use cantrip_oracle as oracle;

/// "Each player sacrifices a nontoken creature of their choice. Roll a d20 and add the toughness of the creature you sacrificed this
/// way. 1—14 | Return a creature card put into a graveyard this way to the battlefield under your control. 15+ | Return up to two."
/// (CR 101.4, 701.21a, 706.2): the toughness is what your creature last had on the battlefield (CR 608.2h), nothing is added when
/// you sacrificed none, and the cards returned are chosen among those that went to a graveyard, whoever owns them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = each_player_sacrifices(g, item.object, 1, |q, id| q.chars(id).is(CardType::Creature) && !q.obj(id).token)?;
    let toughness = sacrificed.iter().filter(|(player, _)| *player == you).map(|&(_, id)| g.chars(id).toughness.unwrap_or(0)).sum();
    let count = match g.roll_die_modified(you, 20, toughness).result {
        1..=14 => select::as_many_as_can(1),
        15.. => select::up_to(2),
        _ => return Ok(()),
    };
    let cards: Vec<ObjectId> = sacrificed
        .into_iter()
        .flat_map(|(_, id)| g.found_all_after_move(id))
        .filter(|&id| !g.obj(id).token && g.obj(id).zone.is(ZoneKind::Graveyard) && g.chars(id).is(CardType::Creature))
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::creature_cards(count))?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DANSE_MACABRE };
