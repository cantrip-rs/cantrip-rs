use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Lands you control" (CR 611.2c): asked as the rule is read, so it takes in the lands that arrive under your control before that
/// untap step (the card's ruling of 2017-07-14).
fn lands_you_control(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Land) && about.player() == Some(q.controller(id))
}

/// "Destroy all creatures. Lands you control don't untap during your next untap step." (CR 701.8a, 611.2a, 611.2c, 502.3): every
/// creature goes at once, then a rule about your lands holds in your next untap step alone.
fn destroy_all_creatures_and_hold_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_creatures(g, item)?;
    g.end_sentence();
    g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::DuringNextUntapStepOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_and_hold_lands),
    lasting_rules: &[LastingRule {
        text: "Lands you control don't untap during your next untap step.",
        rule: LastingRuleKind::DoesntUntap,
        applies: lands_you_control,
    }],
    ..oracle::BONTUS_LAST_RECKONING
};
