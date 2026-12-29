use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileCouncilsDeliberation",
    "exile Council's Deliberation from your graveyard to draw a card?",
    "You scried while you control an Island",
    "Exile it",
    "Don't",
);

/// "You may exile this card from your graveyard. If you do, draw a card." (CR 118.12): asked only while the card is still the one that
/// triggered (CR 400.7); the draw follows from the choice.
fn exile_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        g.exile(item.object);
        g.end_sentence();
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

/// "Whenever you scry, if you control an Island, you may exile this card from your graveyard. If you do, draw a card." The
/// intervening "if" (CR 603.4) is the condition; it is checked again as the trigger resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::draw_a_card),
    abilities: &[triggered(
        triggers::YOU_SCRY,
        exile_to_draw,
        "Whenever you scry, if you control an Island, you may exile this card from your graveyard. If you do, draw a card.",
    )
    .functions_in(IN_A_GRAVEYARD)
    .condition(statics::you_control_a::<{ lands::sub(Subtype::Island) }>)],
    ..oracle::COUNCILS_DELIBERATION
};
