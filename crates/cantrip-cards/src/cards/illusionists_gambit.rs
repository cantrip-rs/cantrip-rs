use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "Cast this spell only during the declare blockers step on an opponent's turn" (CR 601.3).
fn declare_blockers_on_an_opponents_turn(q: &dyn Query, asker: &Asker) -> bool {
    let turn = &q.state().turn;
    turn.step() == Step::DeclareBlockers && q.state().opponents(asker.controller).any(|p| p == turn.active)
}

/// "Remove all attacking creatures from combat and untap them. After this phase, there is an additional combat phase. Each of those
/// creatures attacks that combat if able. They can't attack you or planeswalkers you control that combat." (CR 506.4, 500.8,
/// 508.1c-d, 611.2c): "those creatures" are the ones removed; where they can attack only what they can't attack, they needn't.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacking: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).collect();
    instruction(g, |g| {
        for &id in &attacking {
            g.remove_from_combat(id);
        }
    });
    g.untap_together(&attacking);
    g.end_sentence();
    let phases = g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat)]);
    let Some(&phase) = phases.first() else { return Ok(()) };
    let that_combat = Duration::DuringCombatPhase(phase);
    g.end_sentence();
    instruction(g, |g| {
        for &id in &attacking {
            g.add_lasting_rule(item, 0, Target::Object(id), that_combat);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for &id in &attacking {
            let kind = EffectKind::CantAttackPlayer { player: item.controller, planeswalkers: true, battles: false };
            g.add_effect(item.object, id, kind, that_combat);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    cast_only_if: Some(declare_blockers_on_an_opponents_turn),
    lasting_rules: &[LastingRule {
        text: "Each of those creatures attacks that combat if able.",
        rule: LastingRuleKind::MustAttack,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::ILLUSIONISTS_GAMBIT
};
