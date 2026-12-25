use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_an_enchantment, becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
            |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(2, 4, &[Subtype::Soldier])),
            "Whenever an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/4 Soldier creature.",
        )
        .condition(this_is_an_enchantment),
        ability(cost("{0}"), becomes_an_enchantment, "{0}: This permanent becomes an enchantment."),
    ],
    ..oracle::OPAL_ACROLITH
};
