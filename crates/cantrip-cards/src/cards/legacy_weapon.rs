use cantrip_api::*;
use cantrip_mechanics::{effects, replacements::REVEAL_AND_SHUFFLE_INTO_LIBRARY_INSTEAD_OF_GRAVEYARD, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}{U}{B}{R}{G}"), effects::exile_first_target, "{W}{U}{B}{R}{G}: Exile target permanent.").targets(&[targets::PERMANENT])],
    // "If Legacy Weapon would be put into a graveyard from anywhere, reveal Legacy Weapon and shuffle it into its owner's library
    // instead." (CR 614.1a.)
    replacements: &[REVEAL_AND_SHUFFLE_INTO_LIBRARY_INSTEAD_OF_GRAVEYARD],
    ..oracle::LEGACY_WEAPON
};
