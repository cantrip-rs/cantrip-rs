use cantrip_api::*;
use cantrip_mechanics::{copy, effects, top_of_library, triggers};
use cantrip_oracle as oracle;

const COPY: Question = Question::new(
    "DeceiverCopy",
    "have your other creatures become copies of the revealed card until end of turn?",
    "",
    "They become copies",
    "Don't",
);

const PUT_ON_BOTTOM: Question = Question::new(
    "PutRevealedCardOnBottom",
    "put the revealed card on the bottom of your library?",
    "The revealed card stays on top of your library if you don't",
    "Put it on the bottom",
    "Leave it on top",
);

/// "Reveal the top card of your library. If a creature card is revealed this way, you may have creatures you control other than
/// this creature become copies of that card until end of turn. You may put that card on the bottom of your library"
/// (CR 701.20a, 707.2, 611.2c): the card is revealed whatever it is and stays revealed while the two questions are asked; the
/// creatures are those you control as this resolves. The bottom is offered for any card, whatever was answered before (the
/// ruling). An empty library reveals nothing.
fn reveal_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    if g.chars(top).is(CardType::Creature) && effects::ask_may(g, you, item.object, Purpose::Ask(&COPY))? {
        let others: Vec<ObjectId> =
            g.permanents_of(you).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
        let copied = g.copiable_values(top);
        copy::become_copies(g, item.object, &others, copied, copied, Duration::EndOfTurn);
    }
    g.end_sentence();
    if effects::ask_may(g, you, item.object, Purpose::Ask(&PUT_ON_BOTTOM))? {
        g.arrange_library(you, &[], &[top]);
    }
    g.end_effect_reveal(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        reveal_top_card,
        "At the beginning of combat on your turn, reveal the top card of your library. If a creature card is revealed this way, you may have creatures you control other than this creature become copies of that card until end of turn. You may put that card on the bottom of your library.",
    )],
    ..oracle::DECEIVER_OF_FORM
};
