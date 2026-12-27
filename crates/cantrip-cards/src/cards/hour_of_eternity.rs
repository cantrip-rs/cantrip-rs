use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Exile X target creature cards from your graveyard. For each card exiled this way, create a token that's a copy of that card, except
/// it's a 4/4 black Zombie." (CR 608.2b, 707.9b): the cards still legal are exiled together, and the tokens are created together.
fn exile_for_zombie_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    let copies: Vec<(Copiable, PlayerId)> = exiled
        .iter()
        .map(|&card| (copy::copy_except_its_a(g, item.object, card, Subtype::Zombie, ColorSet::of(Color::Black), 4, 4), item.controller))
        .collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.counted()], exile_for_zombie_copies),
    ..oracle::HOUR_OF_ETERNITY
};
