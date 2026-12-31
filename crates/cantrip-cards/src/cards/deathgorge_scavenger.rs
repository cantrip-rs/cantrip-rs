use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileForDeathgorge",
    "exile the target card?",
    "A creature card gains you 2 life; any other card gives this creature +1/+1 until end of turn",
    "Exile it",
    "Leave it",
);

/// "You may exile target card from a graveyard. If a creature card is exiled this way, you gain 2 life. If a noncreature card is exiled
/// this way, this creature gets +1/+1 until end of turn" (CR 603.5, 608.2c): the choice to exile it is made as the ability resolves, and
/// the reward goes by the card as it is in exile.
fn exile_and_reward(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let exiled = g.exile_all(&[card]);
    g.end_sentence();
    let Some(&exiled) = exiled.first() else { return Ok(()) };
    if g.chars(exiled).is(CardType::Creature) {
        effects::gain_life(g, item, 2)
    } else {
        effects::this_gets::<1, 1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        exile_and_reward,
        "Whenever this creature enters or attacks, you may exile target card from a graveyard. If a creature card is exiled this way, you gain 2 life. If a noncreature card is exiled this way, this creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::DEATHGORGE_SCAVENGER
};
