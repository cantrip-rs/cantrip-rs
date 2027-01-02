use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, if {G} was spent to cast it, destroy target artifact." (CR 603.4): the condition reads the mana spent
/// on the spell that became this creature, so one green mana paid for its generic part is enough.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, if {G} was spent to cast it, destroy target artifact.",
    )
    .targets(&[targets::ARTIFACT])
    .condition(spent::one::<{ Mana::G as u8 }>)],
    ..oracle::TIN_STREET_HOOLIGAN
};
