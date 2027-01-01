use cantrip_api::*;
use cantrip_mechanics::{commander, effects, library, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Battlefield", "put it onto the battlefield?", "", "Put it onto the battlefield", "Put it on the bottom of your library");

/// "Reveal cards from the top of your library until you reveal a nonland permanent card. You may put that card onto the battlefield.
/// Then put all cards revealed this way that weren't put onto the battlefield on the bottom of your library in a random order." (CR
/// 701.20a, 110.4a, 608.2c): a declined card goes to the bottom among the others, and so does a whole library with no such card (the
/// rulings).
fn reveal_a_nonland_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, mut revealed) = library::reveal_until(g, you, &|q, card| targets::is_nonland_permanent_card(&q.chars(card)));
    if let Some(card) = found {
        revealed.push(card);
        if effects::ask_may_enter(g, you, item.object, &[(card, you)], Purpose::Ask(&ASK))? {
            g.put_onto_battlefield(card, you, false)?;
        }
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_a_nonland_permanent),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        commander::copy_this_spell_for_each_time_cast::<false>,
        "When you cast this spell, copy it for each time you've cast your commander from the command zone this game.",
    )],
    ..oracle::GENESIS_STORM
};
