use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control each creature on the battlefield with the greatest power" (CR 208.1, 603.4): every creature on the battlefield
/// whose power is the greatest among them, tied ones included, must be controlled by the asker. Read as the characteristics are
/// now, and at the trigger and again on resolution (CR 603.4). With no creature on the battlefield every one of none is the
/// asker's, so the answer is yes (CR 101.2); no opposing creature then exists to target, so nothing happens.
fn controls_each_greatest_power_creature(q: &dyn Query, asker: &Asker) -> bool {
    let creatures: Vec<(ObjectId, i32)> = q
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| q.chars(id).is(CardType::Creature))
        .map(|id| (id, q.chars(id).power.unwrap_or(0)))
        .collect();
    let Some(greatest) = creatures.iter().map(|&(_, power)| power).max() else { return true };
    creatures.iter().all(|&(id, power)| power != greatest || q.controller(id) == asker.controller)
}

/// "At the beginning of combat on your turn, if you control each creature on the battlefield with the greatest power, gain
/// control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn."
/// (CR 603.2, 603.4, 613.1b, 611.2a, 702.10): the trigger targets a creature an opponent controls (CR 115.1); the control change
/// and the untap and haste go to the target as the ability resolves (CR 608.2b), and nothing happens if it is no longer legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::gain_control_untap_haste_until_end_of_turn,
        "At the beginning of combat on your turn, if you control each creature on the battlefield with the greatest power, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn. (It can attack and {T} this turn.)",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(controls_each_greatest_power_creature)],
    ..oracle::MIGHT_MAKES_RIGHT
};
