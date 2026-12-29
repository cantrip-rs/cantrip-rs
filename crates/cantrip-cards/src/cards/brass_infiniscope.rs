use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost this turn, ..." (CR 605.1a, 603.7b): a mana ability,
/// so adding the mana and setting up the card's delayed ability number 0 are one resolution. The delayed ability triggers
/// once and ends with the turn; a spell paid with this very mana becomes cast after it was set up (CR 601.2i).
fn add_two_and_watch_for_x(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, 2);
    let this = g.card_id(&CARD);
    g.delayed_trigger(DelayedWhen::NextThisTurn, asker.source, asker.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

/// "You draw a card and gain half X life, rounded down." (CR 107.1a, 608.2h): X is that spell's as this ability resolves, or
/// as it last was on the stack once it has left (the rulings); one X however many {X} are in its cost.
fn draw_and_gain_half_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = targets::spell_or_last_known(g, spell).map_or(0, |i| i.x);
    effects::draw(g, item, 1)?;
    g.gain_life(item.controller, (x / 2) as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_n(Mana::C, 2).by(add_two_and_watch_for_x),
        "{T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost this turn, you draw a card and gain half X life, rounded down.",
    )],
    delayed: &[triggered(
        triggers::YOU_CAST_A_SPELL_WITH_X_IN_ITS_MANA_COST,
        draw_and_gain_half_x,
        "When you next cast a spell with {X} in its mana cost this turn, you draw a card and gain half X life, rounded down.",
    )],
    ..oracle::BRASS_INFINISCOPE
};
