use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a colorless spell, this enchantment deals 1 damage to any target." (CR 603.2, 603.3d, 105.2c): the spell's
/// colorlessness is read on the stack, and the target is chosen as the trigger goes on the stack. Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::colorless_spell_you_cast),
        effects::damage_first_target::<1>,
        "Whenever you cast a colorless spell, this enchantment deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::MOLTEN_NURSERY
};
