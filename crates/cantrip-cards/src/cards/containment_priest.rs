use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a nontoken creature would enter and it wasn't cast, exile it instead." (CR 614.1a.) It belongs to another
/// permanent, so it functions only while it is on the battlefield (CR 604.1), and it judges the creature as it would
/// exist there (CR 614.12).
pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        |q, asker, proposal| replacements::uncast_nontoken_creature_would_enter(q, asker, asker.source, proposal),
        |q, asker, proposal| replacements::exiled_instead_of_entering(q, asker, asker.source, proposal),
        "exiles a creature that wasn't cast",
    )],
    ..oracle::CONTAINMENT_PRIEST
};
