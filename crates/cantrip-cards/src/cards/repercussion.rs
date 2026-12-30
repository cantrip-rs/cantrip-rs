use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_CREATURE_IS_DEALT_DAMAGE,
        effects::that_much_damage_to_subject_controller,
        "Whenever a creature is dealt damage, this enchantment deals that much damage to that creature's controller.",
    )
    .damage_amount()],
    ..oracle::REPERCUSSION
};
