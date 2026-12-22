use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 white Kithkin Soldier creature token (CR 111.4).
static KITHKIN_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kithkin Soldier)
};

/// "Create a 1/1 white Kithkin Soldier creature token." (CR 111.2)
fn create_a_kithkin_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KITHKIN_SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}, {Q}"), create_a_kithkin_soldier, "{1}{W}, {Q}: Create a 1/1 white Kithkin Soldier creature token.")],
    ..oracle::PATROL_SIGNALER
};

pub static EXTRA: &[&CardDef] = &[&KITHKIN_SOLDIER];
