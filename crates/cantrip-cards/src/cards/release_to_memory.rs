use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target opponent's graveyard. For each creature card exiled this way, create a 1/1 colorless Spirit creature token."
/// (CR 406.2, 608.2c, 111.1): every card in that graveyard leaves at once, and the creature cards that reached exile are
/// counted there; the Spirits are made together.
fn exile_and_make_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let exiled = g.exile_all(&cards);
    let creatures = exiled.iter().filter(|&&card| g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).is(CardType::Creature)).count();
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::SPIRIT_1_1_COLORLESS, creatures as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], exile_and_make_spirits), ..oracle::RELEASE_TO_MEMORY };

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
