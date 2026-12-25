use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileGamekeeper",
    "exile Gamekeeper to reveal cards until a creature card?",
    "Reveal cards until a creature card: it goes onto the battlefield and the rest into your graveyard",
    "Exile it",
    "Don't",
);

/// "When this creature dies, you may exile it. If you do, reveal cards from the top of your library until you reveal a creature
/// card. Put that card onto the battlefield and put all other cards revealed this way into your graveyard." (CR 603.10a, 118.12,
/// 608.2d, 701.20, 400.7): the choice is asked only while the Gamekeeper is still in the graveyard (`effects::may_exile_it`), and
/// only if it is exiled are cards revealed. The creature enters before the other cards reach the graveyard (CR 608.2c). Without a
/// creature card the whole library is revealed and goes to the graveyard.
fn exile_it_then_reveal_a_creature_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_exile_it(g, item, &ASK)? {
        return Ok(());
    }
    let controller = item.controller;
    let (creature, rest) = library::reveal_until(g, controller, &|q, card| q.chars(card).is(CardType::Creature));
    if let Some(creature) = creature {
        g.put_onto_battlefield(creature, controller, false)?;
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_then_reveal_a_creature_onto_battlefield,
        "When this creature dies, you may exile it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and put all other cards revealed this way into your graveyard.",
    )],
    ..oracle::GAMEKEEPER
};
