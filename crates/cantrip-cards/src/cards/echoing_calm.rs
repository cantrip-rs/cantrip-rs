use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment and all other enchantments with the same name as that enchantment." (CR 115.1, 701.8a): the name is
/// read as the target is destroyed, so the other copies are the enchantments of that name on the battlefield when it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ENCHANTMENT],
        effects::destroy_first_target_and_all_others_with_its_name::<{ CardType::Enchantment as u8 }>,
    ),
    ..oracle::ECHOING_CALM
};
