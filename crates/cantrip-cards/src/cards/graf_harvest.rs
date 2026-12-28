use cantrip_api::*;
use cantrip_mechanics::statics::{have_menace, your_of_subtype};
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Zombie) }>, have_menace, "Zombies you control have menace.")],
    abilities: &[ability(
        cost("{3}{B}").and(exile_from_graveyard_of(1, filters::creature)),
        tokens::create_zombies::<1>,
        "{3}{B}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token.",
    )],
    ..oracle::GRAF_HARVEST
};

/// The Zombie token it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
