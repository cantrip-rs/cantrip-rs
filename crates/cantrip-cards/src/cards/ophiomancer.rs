use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_UPKEEP;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "If you control no Snakes": the intervening "if" (CR 603.4), read as the upkeep begins and again as the ability resolves. A
/// Snake is a permanent with the creature type, through the layers, whoever made it (rulings), the type read through this
/// creature's words (CR 612.2).
fn you_control_no_snakes(q: &dyn Query, asker: &Asker) -> bool {
    let snake = q.words(asker.source).subtype(Subtype::Snake);
    !q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.chars(id).has_subtype(snake))
}

/// "Create a 1/1 black Snake creature token with deathtouch." (CR 111.1): its color and creature type are words of this
/// text, so a text change of the Ophiomancer changes them (CR 612.2a).
fn create_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SNAKE_DEATHTOUCH, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_UPKEEP,
        create_a_snake,
        "At the beginning of each upkeep, if you control no Snakes, create a 1/1 black Snake creature token with deathtouch.",
    )
    .condition(you_control_no_snakes)],
    ..oracle::OPHIOMANCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_DEATHTOUCH];
