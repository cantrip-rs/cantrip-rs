use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

fn creature_or_land(c: &Chars) -> bool {
    c.is(CardType::Creature) || c.is(CardType::Land)
}

/// "Reveal the top five cards of your library. You may put a creature or land card from among them into your hand. Put the
/// rest into your graveyard." (CR 701.20a, 404.3)
fn salvage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_take_one_rest_to_graveyard(g, item.controller, item.object, 5, creature_or_land)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], salvage), ..oracle::GRISLY_SALVAGE };
