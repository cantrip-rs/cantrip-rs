use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Lands you control" (CR 611.2c): asked as the rule is read, so it takes in the lands that arrive under your control before that
/// untap step (the card's ruling of 2017-07-14).
fn lands_you_control(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Land) && about.player() == Some(q.controller(id))
}

/// "Gain control of target artifact, creature, or enchantment. Lands you control don't untap during your next untap step." (CR 613.1b,
/// 611.2a, 611.2c, 502.3): the target changes hands for good, then a rule about your lands holds in your next untap step alone. An
/// illegal target means nothing resolves (CR 608.2b), so the lands untap as usual.
fn take_and_hold_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, object, item.controller, Duration::Indefinite);
    g.end_sentence();
    g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::DuringNextUntapStepOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::artifact_creature_or_enchantment_filter)], take_and_hold_lands),
    lasting_rules: &[LastingRule {
        text: "Lands you control don't untap during your next untap step.",
        rule: LastingRuleKind::DoesntUntap,
        applies: lands_you_control,
    }],
    ..oracle::KEFNETS_LAST_WORD
};
