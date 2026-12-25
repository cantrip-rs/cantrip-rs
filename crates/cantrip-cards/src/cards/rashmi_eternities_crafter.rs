use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. You may cast it without paying its mana cost if it's a spell with lesser mana value. If you
/// don't cast it, put it into your hand." (CR 701.20a, 608.2g, 118.9): lesser than the mana value of the spell that set this off, as
/// that spell is on the stack or last was there (CR 202.3e, 608.2h). The spell the card would become is what is judged, each face of a
/// card with several for itself (`choose::may_cast_free_card`); a land, or a card with no such face, is not asked about. Not cast for
/// whatever reason - too great, a no, a cast given up - it goes to the hand. The card stays revealed until then.
fn reveal_top_cast_a_lesser_spell_or_put_it_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    let cast = match g.mana_value(spell).checked_sub(1) {
        Some(most) => choose::may_cast_free_card(g, you, item.object, top, most, Purpose::CastFoundOrHand)?,
        None => false,
    };
    if !cast {
        g.return_to_hand_revealed(&[top]);
    }
    g.end_effect_reveal(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_SPELL,
        reveal_top_cast_a_lesser_spell_or_put_it_in_hand,
        "Whenever you cast your first spell each turn, reveal the top card of your library. You may cast it without paying its mana cost if it's a spell with lesser mana value. If you don't cast it, put it into your hand.",
    )],
    ..oracle::RASHMI_ETERNITIES_CRAFTER
};
