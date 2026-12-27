use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Choose two target creatures. Untap them. Put two +1/+1 counters on each of them. They gain vigilance, indestructible, and haste
/// until end of turn. After this main phase, there is an additional combat phase. Only the chosen creatures can attack during that
/// combat phase." (CR 500.8, 508.1c, 611.2a). Cast outside a main phase it adds no phase, and so restricts nothing. A target no
/// longer legal is not touched, and the restriction does not apply to it either (CR 608.2b), so it may still attack.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_targets(g, item)?;
    g.end_sentence();
    let creatures = targets::legal_objects(g, item);
    let counters: Vec<_> = creatures.iter().map(|&id| (id, CounterKind::PlusOne, 2)).collect();
    g.add_counters_together(&counters);
    g.end_sentence();
    instruction(g, |g| {
        for &id in &creatures {
            let keywords = Keywords::of(&[Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste]);
            g.add_effect(item.object, id, EffectKind::AddKeywords(keywords), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    if !g.state().turn.step().is_main() {
        return Ok(());
    }
    let chosen: Vec<ObjectId> = g.state().targets(item).iter().filter_map(|t| t.object()).collect();
    let phases = g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat)]);
    g.end_sentence();
    if let Some(&phase) = phases.first() {
        lasting_rules::about_a_choice(g, item, item.controller, &chosen, [0, 0], Duration::DuringCombatPhase(phase));
    }
    Ok(())
}

/// "Only the chosen creatures can attack" (CR 508.1c, 611.2c), as the set of creatures that can't: every one this spell didn't
/// choose, whoever controls it and one that arrives later included.
fn not_chosen(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    about == Target::Player(asker.controller)
        && q.chars(id).is(CardType::Creature)
        && lasting_rules::choices_made_by(q, asker.source, &CARD).iter().any(|(_, chosen)| !chosen.contains(&id))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effect),
    lasting_rules: &[LastingRule {
        text: "Only the chosen creatures can attack during that combat phase.",
        rule: LastingRuleKind::CantAttack,
        applies: not_chosen,
    }],
    ..oracle::LAST_NIGHT_TOGETHER
};
