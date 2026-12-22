use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, creatures you control get +1/+0 and gain haste until end of turn." (CR 603.2, 702.10b). Foretell
/// {4}{R} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Haste]).0 }>,
            "When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.",
        ),
        foretell::ABILITY,
    ],
    foretell: Some(mana("{4}{R}")),
    ..oracle::DOOMSKAR_TITAN
};
