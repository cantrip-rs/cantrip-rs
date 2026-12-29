use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{G}, Sacrifice this creature: Destroy target enchantment." (CR 602.2, 701.8, 701.21a): the mana and the sacrifice are paid as
/// the ability is activated; the target is any enchantment, whoever controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}").and(SACRIFICE_THIS), effects::destroy_first_target, "{1}{G}, Sacrifice this creature: Destroy target enchantment.")
        .targets(&[targets::ENCHANTMENT])],
    ..oracle::ELF_REPLICA
};
