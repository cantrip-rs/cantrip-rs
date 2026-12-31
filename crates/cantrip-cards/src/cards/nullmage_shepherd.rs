use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Tap four untapped creatures you control: Destroy target artifact or enchantment." (CR 701.8a, 602.2): the cost taps four
/// untapped creatures you control, and the target is chosen when the ability is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(4, untapped_creature_you_control),
        effects::destroy_first_target,
        "Tap four untapped creatures you control: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::NULLMAGE_SHEPHERD
};
