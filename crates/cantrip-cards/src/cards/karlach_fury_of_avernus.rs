use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::YOU_ATTACK};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Untap all attacking creatures. They gain first strike until end of turn. After this phase, there is an additional combat
/// phase" (CR 500.8): the creatures attacking as the ability resolves, whoever controls them, and then those same creatures gain
/// first strike, one that was already untapped among them. The sentences are done in order (CR 608.2c).
fn untap_attackers_first_strike_and_extra_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacking = effects::untap_all_attacking_creatures(g);
    g.end_sentence();
    instruction(g, |g| {
        for attacker in attacking {
            effects::gain_until_end_of_turn(g, item.object, attacker, Keyword::FirstStrike);
        }
    });
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_ATTACK,
        untap_attackers_first_strike_and_extra_combat,
        "Whenever you attack, if it's the first combat phase of the turn, untap all attacking creatures. They gain first strike until end of turn. After this phase, there is an additional combat phase.",
    )
    .condition(history::first_combat_phase_of_the_turn)],
    ..oracle::KARLACH_FURY_OF_AVERNUS
};
