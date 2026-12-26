use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target spell. You may choose new targets for it." (CR 112.2, 115.7d).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::gain_control_of_target_spell_and_choose_new_targets),
    ..oracle::AETHERSNATCH
};
