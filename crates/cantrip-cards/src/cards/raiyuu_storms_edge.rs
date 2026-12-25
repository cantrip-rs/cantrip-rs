use cantrip_api::*;
use cantrip_mechanics::{history::first_combat_phase_of_the_turn, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Samurai or Warrior you control attacks alone" (CR 506.5, 508.1m): the only creature declared as an attacker, with
/// one of the two creature types this permanent's text names (CR 612.2). The ability is about that creature.
fn samurai_or_warrior_you_control_attacks_alone(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks_alone(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    let (chars, words) = (q.chars(attacker), q.words(me.source));
    (chars.has_subtype(words.subtype(Subtype::Samurai)) || chars.has_subtype(words.subtype(Subtype::Warrior))).then_some(fired)
}

/// "Untap it. If it's the first combat phase of the turn, there is an additional combat phase after this phase" (CR 701.26b,
/// 500.8): the "if" belongs to the second sentence and is asked as that is done, so in a later combat phase it still untaps.
fn untap_it_and_add_a_combat_phase_in_the_first(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(attacker) = item.subject {
        g.untap(attacker);
    }
    g.end_sentence();
    if first_combat_phase_of_the_turn(g, &g.item_asker(item, item.controller)) {
        g.add_combat_phase();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, samurai_or_warrior_you_control_attacks_alone),
        untap_it_and_add_a_combat_phase_in_the_first,
        "Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat phase of the turn, there is an additional combat phase after this phase.",
    )],
    ..oracle::RAIYUU_STORMS_EDGE
};
