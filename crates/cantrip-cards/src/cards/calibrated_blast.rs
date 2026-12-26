use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a nonland card. Put the revealed cards on the bottom of your library in
/// a random order. When you reveal a nonland card this way, ..." (CR 701.20a, 401.4, 603.12): the last is a reflexive triggered
/// ability, which carries the card's mana value as it was revealed (CR 202.3) and has its target chosen once this has resolved. A
/// library of lands alone is revealed whole, and nothing triggers.
fn reveal_until_a_nonland_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, mut revealed) = library::reveal_until(g, you, &|q, card| !q.chars(card).is(CardType::Land));
    let mana_value = found.map(|card| g.mana_value(card));
    revealed.extend(found);
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    if let Some(mana_value) = mana_value {
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::None, mana_value);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_until_a_nonland_card),
    ways: &[flashback::way(cost("{3}{R}{R}"), "Flashback {3}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    delayed: &[delayed_trigger(
        effects::damage_first_target_x,
        "When you reveal a nonland card this way, Calibrated Blast deals damage equal to that card's mana value to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::CALIBRATED_BLAST
};
