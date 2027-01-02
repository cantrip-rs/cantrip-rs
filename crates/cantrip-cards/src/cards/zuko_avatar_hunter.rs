use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 red Soldier creature token." (CR 111.1, 701.7a)
fn create_a_red_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_RED_2_2, 1).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
        create_a_red_soldier,
        "Whenever you cast a red spell, create a 2/2 red Soldier creature token.",
    )],
    ..oracle::ZUKO_AVATAR_HUNTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_RED_2_2];
