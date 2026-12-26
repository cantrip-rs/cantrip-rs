use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You can't attack that player this turn" (CR 508.1c): every creature the caster controls as attackers are declared, whenever it came
/// under their control. A planeswalker that player controls may still be attacked.
fn creature_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.controller(id) == asker.controller
}

/// "Gain control of all creatures target opponent controls until end of turn. Untap those creatures. They gain haste until end of turn.
/// You can't attack that player this turn. You can't sacrifice those creatures this turn." (CR 611.2a, 611.2c, 508.1c, 701.21a): the
/// caster alone can't sacrifice them; another player who takes one can.
fn call(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    effects::gain_control_untap_and_haste_until_end_of_turn(g, item, &creatures);
    g.end_sentence();
    g.add_lasting_rule(item, 0, Target::Player(opponent), Duration::EndOfTurn);
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::CantBeSacrificedByYou, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], call),
    lasting_rules: &[LastingRule {
        text: "You can't attack that player this turn.",
        rule: LastingRuleKind::CantAttackYou,
        applies: creature_you_control,
    }],
    ..oracle::CALL_FOR_AID
};
