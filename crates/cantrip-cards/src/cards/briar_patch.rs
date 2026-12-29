use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature attacks you, it gets -1/-0 until end of turn." (CR 603.2): the attacking creature is the trigger's subject,
/// so `triggers::subject_gets` gives only that creature -1/-0.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_ATTACKS_YOU,
        triggers::subject_gets::<-1, 0>,
        "Whenever a creature attacks you, it gets -1/-0 until end of turn.",
    )],
    ..oracle::BRIAR_PATCH
};
