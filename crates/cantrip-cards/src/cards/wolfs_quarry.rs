use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// The 1/1 green Boar creature token with "When this token dies, create a Food token.": the Food is made under the controller the
/// Boar had as it died (CR 603.10a).
pub static BOAR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[triggered(THIS_DIES, tokens::create_a_food_token, "When this token dies, create a Food token.")],
    ..token!(Boar)
};

/// "Create three 1/1 green Boar creature tokens" (CR 111.1): made together, one event.
fn three_boars(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BOAR, 3)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&BOAR, &tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[], three_boars), ..oracle::WOLFS_QUARRY };
