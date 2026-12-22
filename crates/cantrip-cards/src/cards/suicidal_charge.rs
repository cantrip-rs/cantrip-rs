use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -1/-1 until end of turn. Those creatures attack this turn if able." (CR 611.2c,
/// 611.2a, 508.1d). The creatures are the ones on the battlefield as this resolves: a creature an opponent puts onto the
/// battlefield later this turn is neither pumped nor made to attack. Each one named gets its own copy of the must-attack
/// rule, which applies only to that object (`combat::MUST_ATTACK_THIS_TURN`).
fn creatures_your_opponents_control_get_minus_one_and_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let affected = effects::pump_creatures_your_opponents_control(g, item, -1, -1);
    g.end_sentence();
    // The second sentence's rules are one instruction, however many creatures it names (CR 608.2c).
    g.one_instruction(&mut |g| {
        for &creature in &affected {
            g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
        }
        Ok(())
    })
}

/// "Sacrifice this enchantment" (CR 701.21a): the sacrifice is the cost, so the enchantment is gone before this resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        creatures_your_opponents_control_get_minus_one_and_attack,
        "Sacrifice this enchantment: Creatures your opponents control get -1/-1 until end of turn. Those creatures attack this turn if able.",
    )],
    lasting_rules: &[combat::MUST_ATTACK_THIS_TURN],
    ..oracle::SUICIDAL_CHARGE
};
