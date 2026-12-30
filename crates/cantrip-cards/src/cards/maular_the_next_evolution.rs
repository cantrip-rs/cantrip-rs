use cantrip_api::*;
use cantrip_mechanics::{double, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with mana value 7 or greater attacks" (CR 508.3a, 202.3): its mana value as it is declared.
fn a_big_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Attacks { attacker, .. } if q.mana_value(attacker) >= 7 => triggers::creature_you_control_attacks(q, me, event),
        _ => None,
    }
}

/// "Double its power and toughness until end of turn." (CR 701.10a): a creature that has left is not doubled.
fn double_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if g.is_on_battlefield(creature) {
        double::power_and_toughness(g, item.object, creature);
    }
    Ok(())
}

/// "Rulebreaker" is a deck-construction rule (CR 903.5e), checked where decks are (`DeckRules`), and does nothing in a game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_big_creature_you_control_attacks),
        double_it,
        "Whenever a creature you control with mana value 7 or greater attacks, double its power and toughness until end of turn.",
    )],
    ..oracle::MAULAR_THE_NEXT_EVOLUTION
};
