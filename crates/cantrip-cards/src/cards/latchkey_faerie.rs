use cantrip_api::*;
use cantrip_mechanics::{effects, prowl, triggers};
use cantrip_oracle as oracle;

fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{2}{U}"), "Prowl {2}{U}")],
    abilities: &[
        triggered(triggers::THIS_ENTERS, draw_a_card, "When this creature enters, if its prowl cost was paid, draw a card.")
            .condition(prowl::its_cost_was_paid),
    ],
    ..oracle::LATCHKEY_FAERIE
};
