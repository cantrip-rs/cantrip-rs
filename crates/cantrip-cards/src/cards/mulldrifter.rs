use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, evoke};
use cantrip_oracle as oracle;

/// "When this creature enters, draw two cards" (CR 121.1).
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{2}{U}")), "Evoke {2}{U}")],
    abilities: &[
        evoke::sacrifice_trigger("When Mulldrifter enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, draw_two, "When this creature enters, draw two cards."),
    ],
    ..oracle::MULLDRIFTER
};
