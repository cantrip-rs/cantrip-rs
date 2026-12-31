use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, emerge, statics::creature_spells_you_cast, targets::filters, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Exile", "exile your hand?", "If you do, draw three cards", "Exile, draw three", "Keep your hand");

/// "You may exile your hand. If you do, draw three cards": an empty hand may be exiled too, and three cards are drawn (ruling
/// 2024-06-07).
fn exile_hand_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
        let hand = g.state().zone(Zone::hand(you)).to_vec();
        g.exile_all(&hand);
        g.end_sentence();
        g.draw(you, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{6}{R}{R}"), filters::creature, "Emerge {6}{R}{R}")],
    abilities: &[triggered(CAST_THIS_SPELL, exile_hand_and_draw, "When you cast this spell, you may exile your hand. If you do, draw three cards.")],
    spell_alternatives: &[emerge::granted(creature_spells_you_cast, "Emerge\u{2014}its mana cost")],
    ..oracle::HERIGAST_ERUPTING_NULLKITE
};
