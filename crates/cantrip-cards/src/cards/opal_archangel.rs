use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(5, 5, &[Subtype::Angel]).with(&[Keyword::Flying, Keyword::Vigilance])),
        "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 5/5 Angel creature with flying and vigilance.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::OPAL_ARCHANGEL
};
