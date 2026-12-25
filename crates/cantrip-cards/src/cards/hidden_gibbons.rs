use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_a_spell_of_types::<{ triggers::types::INSTANT }>),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(4, 4, &[Subtype::Ape])),
        "When an opponent casts an instant spell, if this permanent is an enchantment, it becomes a 4/4 Ape creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::HIDDEN_GIBBONS
};
