use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another nontoken Zombie you control dies, create a 2/2 black Zombie creature token." (CR 603.10a,
/// 111.1): "nontoken" qualifies only the other Zombie, and a token Zombie's death does not trigger it, so it makes no endless chain.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_nontoken_of_subtype_you_control_dies::<{ lands::sub(Subtype::Zombie) }>),
        tokens::create_zombies::<1>,
        "Whenever this creature or another nontoken Zombie you control dies, create a 2/2 black Zombie creature token.",
    )],
    ..oracle::HEADLESS_RIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
