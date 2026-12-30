use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may exile target creature card from a graveyard. If you do, you gain 2 life." The answer is asked as the ability resolves
/// (CR 608.2d), and the card is exiled and the life gained only if the target is still legal and the answer is yes (CR 608.2b).
const EXILE_TARGET_CARD: Question = Question::new("ExileTargetCard", "exile the target creature card?", "", "Exile it", "Leave it");

fn exile_creature_card_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_TARGET_CARD))? {
        g.exile_all(&[card]);
        g.end_sentence();
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_creature_card_gain_two,
        "When this creature enters, you may exile target creature card from a graveyard. If you do, you gain 2 life.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::CARRION_IMP
};
