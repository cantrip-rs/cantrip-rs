use cantrip_api::*;
use cantrip_mechanics::{choose, each_player_sacrifices, select, targets};
use cantrip_oracle as oracle;

/// "Each player sacrifices a creature of their choice. If you sacrificed a creature this way, you may return another permanent card from
/// your graveyard to the battlefield." (CR 101.4, 701.21a, 608.2c): all choose in turn order and sacrifice together; then the card is
/// chosen, never the one sacrificed (CR 400.7).
fn rise(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = each_player_sacrifices(g, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    let mine: Vec<ObjectId> = sacrificed.into_iter().filter(|&(player, _)| player == you).map(|(_, creature)| creature).collect();
    if mine.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let became: Vec<ObjectId> = mine.into_iter().flat_map(|creature| g.found_all_after_move(creature)).collect();
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(you)
        .filter(|card| !became.contains(card) && targets::is_permanent_card(&g.chars(*card)))
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::cards(select::up_to(1)).called("permanent card"))?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield(card, you, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], rise), ..oracle::RISE_OF_THE_WITCH_KING };
