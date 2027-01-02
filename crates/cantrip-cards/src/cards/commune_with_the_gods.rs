use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

fn creature_or_enchantment(c: &Chars) -> bool {
    c.is(CardType::Creature) || c.is(CardType::Enchantment)
}

/// "Reveal the top five cards of your library. You may put a creature or enchantment card from among them into your hand. Put
/// the rest into your graveyard." (CR 701.20a, 404.3)
fn commune(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_take_one_rest_to_graveyard(g, item.controller, item.object, 5, creature_or_enchantment)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], commune), ..oracle::COMMUNE_WITH_THE_GODS };
