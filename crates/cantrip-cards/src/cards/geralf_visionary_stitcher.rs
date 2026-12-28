use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, your_of_subtype};
use cantrip_mechanics::targets::filters::another_nontoken_creature;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

/// The blue Zombie creature token; its size is given as it is made.
static BLUE_ZOMBIE: CardDef = CardDef { colors: Some(ColorSet::of(Color::Blue)), power: Some(0), toughness: Some(0), ..tokens::ZOMBIE };

/// "Create an X/X blue Zombie creature token, where X is the sacrificed creature's toughness." (CR 608.2h, 111.4): the
/// toughness it had as it last existed on the battlefield.
fn create_a_zombie_as_tough(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let x = g.chars(sacrificed).toughness.unwrap_or(0);
    tokens::create_sized(g, item.object, item.controller, &BLUE_ZOMBIE, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Zombie) }>, have_flying, "Zombies you control have flying.")],
    abilities: &[ability(
        cost("{U}, {T}").and(sacrifice(1, another_nontoken_creature)),
        create_a_zombie_as_tough,
        "{U}, {T}, Sacrifice another nontoken creature: Create an X/X blue Zombie creature token, where X is the sacrificed creature's toughness.",
    )],
    ..oracle::GERALF_VISIONARY_STITCHER
};

/// The token it makes.
pub static EXTRA: &[&CardDef] = &[&BLUE_ZOMBIE];
