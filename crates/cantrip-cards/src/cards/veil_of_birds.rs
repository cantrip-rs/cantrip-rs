use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(1, 1, &[Subtype::Bird]).with(&[Keyword::Flying])),
        "When an opponent casts a spell, if this permanent is an enchantment, it becomes a 1/1 Bird creature with flying.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::VEIL_OF_BIRDS
};
