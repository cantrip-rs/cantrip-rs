use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING;
use cantrip_oracle as oracle;

/// "If a creature dealt damage by this creature this turn would die, exile it instead." as a static replacement (CR 614.1a, 700.4):
/// it reads only this creature's own damage this turn, and it works only while this creature is on the battlefield.
pub static CARD: CardDef = CardDef {
    replacements: &[CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING],
    ..oracle::KUMANOS_PUPILS
};
