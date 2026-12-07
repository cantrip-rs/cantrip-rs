use cantrip_api::*;
use cantrip_mechanics::triggers::{annihilator, CAST_THIS_SPELL};
use cantrip_mechanics::{effects, evoke};
use cantrip_oracle as oracle;

/// "When you cast this spell, draw two cards" (CR 121.1).
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{2}{U}")), "Evoke {2}{U}")],
    abilities: &[
        triggered(CAST_THIS_SPELL, draw_two, "When you cast this spell, draw two cards."),
        annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)"),
        evoke::sacrifice_trigger("When Nulldrifter enters, if its evoke cost was paid, its controller sacrifices it."),
    ],
    ..oracle::NULLDRIFTER
};
