use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 red Elemental creature token that Molten Birth makes (CR 111.1).
pub static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Elemental)
};

/// "Create two 1/1 red Elemental creature tokens, then flip a coin. If you win the flip, return Molten Birth to its owner's
/// hand." (CR 111.1, 705.1, 400.3). The spell returns to hand as it resolves, after the tokens are made.
fn create_then_flip_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL, 2)?;
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_then_flip_and_return), ..oracle::MOLTEN_BIRTH };

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
