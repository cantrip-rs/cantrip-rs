use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, effects, hand, storm, targets};
use cantrip_oracle as oracle;

/// "Discard a card, then draw a card. When you discard a nonland card this way, ..." (CR 701.9a, 121.1, 603.12): the last is a
/// reflexive triggered ability about the card discarded, whose target is chosen once this has resolved, with the card drawn known.
/// With no card in hand nothing is discarded, the draw still happens and nothing triggers.
fn discard_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = choose_from_hand(g, you, item.object, 1)?;
    let discarded = g.discard_together(&chosen);
    effects::draw_a_card(g, item)?;
    for card in discarded {
        if hand::discarded_nonland_card(g, card) {
            g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::Object(card));
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], discard_then_draw),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    delayed: &[delayed_trigger(
        effects::damage_first_target_equal_to_the_spells_mana_value,
        "When you discard a nonland card this way, Fiery Encore deals damage equal to that card's mana value to target creature or planeswalker.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::FIERY_ENCORE
};
