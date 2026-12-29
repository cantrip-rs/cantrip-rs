use cantrip_api::*;
use cantrip_mechanics::{combat, effects, megamorph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "Creatures with power less than this creature's power can't block it." (CR 509.1b): compared as blocks are declared (the
/// ruling). "When this creature is turned face up, return target card from your graveyard to your hand." (CR 702.37e, 603.3d).
/// Megamorph {1}{G} (CR 702.37b).
pub static CARD: CardDef = CardDef {
    block_rules: &[combat::power_less_than_its_cant_block_it],
    ways: &[megamorph::way(Cost::mana(mana("{1}{G}")), "Megamorph {1}{G}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::return_first_target_to_hand,
        "When this creature is turned face up, return target card from your graveyard to your hand.",
    )
    .targets(&[targets::CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::DEN_PROTECTOR
};
