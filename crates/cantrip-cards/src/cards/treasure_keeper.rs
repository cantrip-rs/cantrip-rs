use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

fn reveal_until_a_cheap_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_nonland_cast_it_free_rest_to_bottom(g, item, &|q, card| q.mana_value(card) <= 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        reveal_until_a_cheap_card,
        "When this creature dies, reveal cards from the top of your library until you reveal a nonland card with mana value 3 or less. You may cast that card without paying its mana cost. Put all revealed cards not cast this way on the bottom of your library in a random order.",
    )],
    ..oracle::TREASURE_KEEPER
};
