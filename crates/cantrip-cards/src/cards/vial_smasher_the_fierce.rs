use cantrip_api::*;
use cantrip_mechanics::{choose, combat, library, triggers};
use cantrip_oracle as oracle;

/// "Choose an opponent at random. Vial Smasher deals damage equal to that spell's mana value to that player or a planeswalker
/// that player controls." (CR 608.2d, 120.3, 202.3e, 608.2h): the opponent is chosen at random as it resolves, then the
/// controller picks the recipient, with no chance to respond between (the ruling of 2020-11-10). The mana value is that of
/// the spell as it is on the stack, X counted, or as it last was there.
fn smash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let Some(opponent) = library::random_of(g, &opponents) else { return Ok(()) };
    let recipients = combat::player_or_their_planeswalkers(g, opponent);
    if let Some(recipient) = choose::one_target(g, item.controller, item.object, recipients, "Deal damage to")? {
        let amount = g.mana_value(spell);
        g.damage(item.object, recipient, amount);
    }
    Ok(())
}

/// Partner is a deck-building rule (CR 702.124a) with nothing to do in the game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_SPELL,
        smash,
        "Whenever you cast your first spell each turn, choose an opponent at random. Vial Smasher deals damage equal to that spell's mana value to that player or a planeswalker that player controls.",
    )],
    ..oracle::VIAL_SMASHER_THE_FIERCE
};
