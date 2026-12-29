use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target activated ability, triggered ability, or legendary spell" (CR 115.1a, 205.4a): a mana ability is never on the stack (CR 605.3b).
fn ability_or_legendary_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::activated_or_triggered_ability_filter(q, asker, t)
        || (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Counter target activated ability, triggered ability, or legendary spell." (CR 701.6a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(ability_or_legendary_spell)], effects::counter_first_target_spell_or_ability),
    ..oracle::TALES_END
};
