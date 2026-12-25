use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Snake creature token. If you control ten or more creatures, flip this creature." (CR 608.2c, 710.4): the count
/// is made after the token is, so the token can be the tenth creature.
fn create_a_snake_then_flip_at_ten_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SNAKE_1_1, 1)?;
    if creatures_you_control(g, item.controller) >= 10 {
        effects::flip_self(g, item)?;
    }
    Ok(())
}

/// Shidako, Broodmistress, the flipped half (CR 710.1b): "{G}, Sacrifice a creature: Target creature gets +3/+3 until end of turn."
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(sacrifice(1, targets::filters::creature)),
        effects::target_creature_gets::<3, 3>,
        "{G}, Sacrifice a creature: Target creature gets +3/+3 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SHIDAKO_BROODMISTRESS
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}").and(TAP),
        create_a_snake_then_flip_at_ten_creatures,
        "{2}{G}, {T}: Create a 1/1 green Snake creature token. If you control ten or more creatures, flip this creature.",
    )],
    flip: Some(&FLIPPED),
    ..oracle::OROCHI_EGGWATCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1];
