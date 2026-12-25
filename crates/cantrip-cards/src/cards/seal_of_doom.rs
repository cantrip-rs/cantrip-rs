use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated." (CR 602.2, 701.8, 701.19c): the
/// sacrifice is a cost paid as the ability is activated; the destroy needs a nonblack creature target and ignores any
/// regeneration shield. Dark Banishing and Crumble print the no-regeneration destroy.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::destroy_first_target_no_regen,
        "Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated.",
    )
    .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::SEAL_OF_DOOM
};
