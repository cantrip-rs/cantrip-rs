use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::exile_first_target_spell_with_this, "When this enchantment enters, exile target spell.")
            .targets(&[targets::SPELL]),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_hand,
            "When this enchantment leaves the battlefield, return the exiled card to its owner's hand.",
        ),
    ],
    spell_rules: &[statics::opponents_cant_cast_spells_named_as_exiled_card],
    ..oracle::ASHIOKS_ERASURE
};
