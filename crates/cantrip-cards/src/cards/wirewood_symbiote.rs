use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Return an Elf you control to its owner's hand: Untap target creature. Activate only once each turn." The Elf returned is
/// the cost (CR 118.3), so the ability can be activated with the Elf being any Elf permanent of yours, and the creature
/// targeted is any creature (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        return_to_hand(1, targets::filters::land_type::<{ lands::sub(Subtype::Elf) }>),
        effects::untap_targets,
        "Return an Elf you control to its owner's hand: Untap target creature. Activate only once each turn.",
    )
    .targets(&[targets::CREATURE])
    .once_each_turn()],
    ..oracle::WIREWOOD_SYMBIOTE
};
