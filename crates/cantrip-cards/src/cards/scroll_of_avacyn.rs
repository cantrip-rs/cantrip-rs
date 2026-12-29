use cantrip_api::*;
use cantrip_mechanics::permanents_with_subtype_you_control;
use cantrip_oracle as oracle;

/// "{1}, Sacrifice this artifact: Draw a card. If you control an Angel, you gain 5 life" (CR 119.3, 701.21a): the Angel check is
/// made as the ability resolves.
fn draw_a_card_and_gain_five_life_if_you_control_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    let angel = g.words(item.object).subtype(Subtype::Angel);
    if permanents_with_subtype_you_control(g, item.controller, angel) > 0 {
        g.gain_life(item.controller, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        draw_a_card_and_gain_five_life_if_you_control_an_angel,
        "{1}, Sacrifice this artifact: Draw a card. If you control an Angel, you gain 5 life.",
    )],
    ..oracle::SCROLL_OF_AVACYN
};
