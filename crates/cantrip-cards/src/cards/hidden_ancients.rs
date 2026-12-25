use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_a_spell_of_types::<{ triggers::types::ENCHANTMENT }>),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(5, 5, &[Subtype::Treefolk])),
        "When an opponent casts an enchantment spell, if this permanent is an enchantment, it becomes a 5/5 Treefolk creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::HIDDEN_ANCIENTS
};
