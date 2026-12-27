use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature spell with mana value 4 or less" (CR 115.1, 202.3): `targets::CREATURE_SPELL`, of a mana value that counts the X its
/// controller announced (CR 202.3e).
fn creature_spell_with_mana_value_4_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= 4)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[target(creature_spell_with_mana_value_4_or_less)], effects::counter_first_target_into_exile),
    ..oracle::HORRIBLY_AWRY
};
