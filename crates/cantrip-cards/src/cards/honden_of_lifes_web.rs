use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Spirit creature token for each Shrine you control" (CR 111.1, 608.2h): counted as the ability
/// resolves, the tokens made at once.
fn a_spirit_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_x_where_x_is_the_number_you_control(g, item, &tokens::SPIRIT_1_1_COLORLESS, Subtype::Shrine)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        a_spirit_for_each_shrine,
        "At the beginning of your upkeep, create a 1/1 colorless Spirit creature token for each Shrine you control.",
    )],
    ..oracle::HONDEN_OF_LIFES_WEB
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
