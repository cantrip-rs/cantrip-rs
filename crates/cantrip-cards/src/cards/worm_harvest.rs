use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 black and green Worm creature token for each land card in your graveyard" (CR 701.7a): counted as the spell
/// resolves, the land card discarded to retrace included (CR 608.2c); a token is never a card in a graveyard.
fn worms_for_lands_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let lands = g.state().graveyard_cards(player).filter(|&c| g.chars(c).is(CardType::Land)).count() as u32;
    tokens::create(g, player, &tokens::BLACK_AND_GREEN_WORM, lands)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[], worms_for_lands_in_your_graveyard),
    ..oracle::WORM_HARVEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_AND_GREEN_WORM];
