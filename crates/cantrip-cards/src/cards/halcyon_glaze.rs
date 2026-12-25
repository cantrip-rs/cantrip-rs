use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_in_addition, CreatureForm};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        |g, item| becomes_creature_in_addition(g, item, &CreatureForm::new(4, 4, &[Subtype::Illusion]).with(&[Keyword::Flying]), Duration::EndOfTurn),
        "Whenever you cast a creature spell, this enchantment becomes a 4/4 Illusion creature with flying in addition to its other types until end of turn.",
    )],
    ..oracle::HALCYON_GLAZE
};
