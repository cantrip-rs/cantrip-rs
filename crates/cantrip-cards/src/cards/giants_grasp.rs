use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant Giant you control" (CR 702.5a): a permanent with the creature type Giant, read through this Aura's words (CR 612.2),
/// that its controller controls; an Aura on a Giant that changes hands goes to the graveyard (CR 704.5m), and the permanent it
/// took goes back (CR 611.2b).
pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Giant) }>)),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_of_target_while_source_on_battlefield,
        "When this Aura enters, gain control of target nonland permanent for as long as this Aura remains on the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::GIANTS_GRASP
};
