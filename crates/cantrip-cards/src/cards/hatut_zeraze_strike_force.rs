use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            commander::copy_this_spell_for_each_time_cast::<false>,
            "When you cast this spell, copy it for each time you've cast your commander from the command zone this game.",
        ),
        triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy up to one target artifact or enchantment.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.optional()]),
    ],
    ..oracle::HATUT_ZERAZE_STRIKE_FORCE
};
