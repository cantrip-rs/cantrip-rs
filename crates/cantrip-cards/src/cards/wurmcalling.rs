use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The X/X green Wurm creature token it makes (CR 111.4): 0/0 here, its size given as it is made (`tokens::create_sized`).
pub static WURM_X_X: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Wurm)
};

/// "Create an X/X green Wurm creature token" (CR 107.3a, 111.1).
fn create_a_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = i32::try_from(item.x).unwrap_or(i32::MAX);
    tokens::create_sized(g, item.object, item.controller, &WURM_X_X, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    replacements: &[BUYBACK],
    spell: spell(&[], create_a_wurm),
    ..oracle::WURMCALLING
};

pub static EXTRA: &[&CardDef] = &[&WURM_X_X];
