use cantrip_api::*;
use cantrip_mechanics::{counter_target_spell_or_ability, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Counter target instant spell, sorcery spell, activated ability, or triggered ability." (CR 115.1, 603.6a, 701.6a): the target is
/// chosen as the trigger goes on the stack. It is countered as this resolves only while it is still a legal target (CR 608.2b).
fn counter_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_spell_or_ability(g, item, 0);
    Ok(())
}

/// The filter for "instant spell, sorcery spell, activated ability, or triggered ability": a target that is any of those.
fn instant_sorcery_or_ability(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::instant_or_sorcery_spell_filter(q, asker, t) || targets::activated_or_triggered_ability_filter(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, counter_it, "When this creature enters, counter target instant spell, sorcery spell, activated ability, or triggered ability.")
        .targets(&[target(instant_sorcery_or_ability)])],
    ..oracle::SISTER_OF_SILENCE
};
