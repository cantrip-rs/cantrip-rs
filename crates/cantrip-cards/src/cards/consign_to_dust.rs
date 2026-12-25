use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {2}{G} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{2}{G}"))],
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, TargetSpec::ANY_NUMBER)], effects::destroy_each_target),
    ..oracle::CONSIGN_TO_DUST
};
