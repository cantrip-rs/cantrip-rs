use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Untap target Goat" (CR 115.1, 205.3m): a permanent, any controller's, with the creature type Goat, as this creature's text names
/// it (CR 612.2). The untap comes first, then the control, then the haste (CR 608.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::untap_gain_control_and_haste_until_end_of_turn,
        "When this creature enters, untap target Goat and gain control of it until end of turn. It gains haste until end of turn.",
    )
    .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Goat) }>)])],
    ..oracle::GOATNAPPER
};
