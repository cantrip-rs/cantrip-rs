use cantrip_api::*;
use cantrip_mechanics::replacements::DAMAGE_TO_YOU_AND_YOUR_OTHER_PERMANENTS_IS_DEALT_TO_THIS;
use cantrip_oracle as oracle;

/// "All damage that would be dealt to you and other permanents you control is dealt to this creature instead." (CR 614.1a):
/// the shared replacement Ancient Adamantoise prints.
pub static CARD: CardDef = CardDef {
    replacements: &[DAMAGE_TO_YOU_AND_YOUR_OTHER_PERMANENTS_IS_DEALT_TO_THIS],
    ..oracle::PALISADE_GIANT
};
