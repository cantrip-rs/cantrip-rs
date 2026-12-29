use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The X/X green Ooze creature token (CR 111.4): 0/0 as defined, its size given as it is made (`tokens::create_sized`).
pub static OOZE_X_X_GREEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Ooze)
};

/// "Create X X/X green Ooze creature tokens." (CR 107.3a, 111.4): X as announced, the tokens made together; X = 0 makes none.
fn create_x_oozes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x;
    tokens::create_sized(g, item.object, item.controller, &OOZE_X_X_GREEN, (x as i32, x as i32), x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_x_oozes), ..oracle::GELATINOUS_GENESIS };

pub static EXTRA: &[&CardDef] = &[&OOZE_X_X_GREEN];
