use cantrip_api::*;
use cantrip_mechanics::counter_target_ability;
use cantrip_oracle as oracle;

/// "Target activated or triggered ability from a noncreature source" (CR 115.1, 113.3, 113.7a): an ability on the stack (a mana
/// ability never is, CR 605.3b) whose source is not a creature, as the source last existed if it has left the battlefield. Only
/// Dissonant Wave prints it.
fn noncreature_source_ability(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|i| i.serial == serial && i.kind != StackKind::Spell && !q.chars(i.object).is(CardType::Creature))
}

/// "Counter target activated or triggered ability from a noncreature source." (CR 701.6a, 115.1, 608.2b).
pub static DISSONANT_WAVE: CardDef = CardDef {
    spell: spell(&[target(noncreature_source_ability)], |g, item| {
        counter_target_ability(g, item, 0);
        Ok(())
    }),
    ..oracle::DISSONANT_WAVE
};

pub static CARD: CardDef = CardDef { adventure: Some(&DISSONANT_WAVE), ..oracle::EMERALD_DRAGON };

pub static EXTRA: &[&CardDef] = &[&DISSONANT_WAVE];
