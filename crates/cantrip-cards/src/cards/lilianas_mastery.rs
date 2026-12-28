use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Zombies you control get +1/+1." (CR 613.4c, layer 7c)
    statics: &[static_ability(Layer::PtModify, your_of_subtype::<{ lands::sub(Subtype::Zombie) }>, plus_pt::<1, 1>, "Zombies you control get +1/+1.")],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_zombies::<2>,
        "When this enchantment enters, create two 2/2 black Zombie creature tokens.",
    )],
    ..oracle::LILIANAS_MASTERY
};

/// The Zombie tokens it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
