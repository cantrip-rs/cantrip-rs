use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return all creatures blocking or blocked by target creature to their owner's hand": the creatures in either relation to the
/// target as the spell resolves (CR 509.1g-h), all at once. The target itself stays.
fn return_what_fights_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut returned = g.creatures_blocking(creature);
    returned.extend(g.creatures_blocked_by(creature));
    g.return_to_hand(&returned);
    Ok(())
}

pub static TRIAL: CardDef = CardDef { spell: spell(&[targets::CREATURE], return_what_fights_the_target), ..oracle::TRIAL };

/// "Multicolored spell": a spell of two or more colors (CR 105.2b), a split card's half judged alone (CR 709.3a).
fn multicolored_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.0.count_ones() >= 2)
}

/// Error: "Counter target multicolored spell."
pub static ERROR: CardDef = CardDef {
    spell: spell(&[target(multicolored_spell)], effects::counter_first_target),
    ..oracle::ERROR
};

pub static CARD: CardDef = CardDef { split: Some((&TRIAL, &ERROR)), ..oracle::TRIAL_ERROR };

pub static EXTRA: &[&CardDef] = &[&TRIAL, &ERROR];
