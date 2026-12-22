use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{7}{G}"), targets::filters::creature, "Emerge {7}{G}")],
    abilities: &[triggered(
        CAST_THIS_SPELL,
        effects::may_destroy_first_target,
        "When you cast this spell, you may destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::MOCKERY_OF_NATURE
};
