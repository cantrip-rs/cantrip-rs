use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "Return target spell or nonland permanent an opponent controls to its owner's hand. You may cast an instant or sorcery spell
/// with equal or lesser mana value from your hand without paying its mana cost." (CR 608.2c-d, 608.2g-h, 118.9): the mana value
/// is that of the returned object as it last existed, so a spell's includes the X it was cast with and a permanent's counts X as 0
/// (CR 202.3e, the rulings). The spell cast is judged as the spell it would be cast as, X being 0 (CR 107.3b, 601.3e). The
/// returned card may be the one cast, if it went to your hand. An illegal target ends the whole spell (CR 608.2b).
fn press(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(returned) = targets::object(g, item, 0) else { return Ok(()) };
    let most = g.mana_value(returned);
    let you = item.controller;
    effects::return_first_target_spell_or_permanent_to_hand(g, item)?;
    g.end_sentence();
    choose::may_cast_from_hand_free(g, you, item.object, "instant or sorcery", |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && way.mana_value <= most
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_NONLAND_PERMANENT_AN_OPPONENT_CONTROLS], press),
    ..oracle::PRESS_THE_ENEMY
};
