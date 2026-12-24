use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Its controller creates a 1/1 green Snake creature token" (CR 111.1, 608.2h): the player who controls the land that entered as this
/// resolves, or who last did if it has left the battlefield.
fn its_controller_creates_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(land) = item.subject.object() {
        let controller = g.controller(land);
        tokens::create(g, controller, &tokens::SNAKE_1_1, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::a_land_enters),
        its_controller_creates_a_snake,
        "Whenever a land enters, its controller creates a 1/1 green Snake creature token.",
    )],
    ..oracle::SEED_THE_LAND
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1];
