use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 8/8 Beast creature token that's red, green, and white (CR 111.4, 105.2b).
static BEAST: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(8),
    toughness: Some(8),
    ..token!(Beast)
};

/// "Create an 8/8 Beast creature token that's red, green, and white" (CR 111.1).
fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BEAST, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, create_a_beast, "{T}: Create an 8/8 Beast creature token that's red, green, and white.")],
    ..oracle::GODSIRE
};

pub static EXTRA: &[&CardDef] = &[&BEAST];
