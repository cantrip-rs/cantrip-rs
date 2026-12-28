use cantrip_api::*;
use cantrip_mechanics::{history::first_combat_phase_of_the_turn, triggers};
use cantrip_oracle as oracle;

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
        triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        untap_it_and_add_a_combat_phase_in_the_first,
        "Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat phase of the turn, there is an additional combat phase after this phase.",
    )],
    ..oracle::RAIYUU_STORMS_EDGE
};
