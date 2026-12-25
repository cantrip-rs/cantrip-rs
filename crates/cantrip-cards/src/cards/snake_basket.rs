use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 1/1 green Snake creature tokens" (CR 111.1): X is the value announced for {X} (CR 107.3a), and an X of 0 makes none.
fn create_x_snakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SNAKE_1_1, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(SACRIFICE_THIS),
        create_x_snakes,
        "{X}, Sacrifice this artifact: Create X 1/1 green Snake creature tokens. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::SNAKE_BASKET
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1];
