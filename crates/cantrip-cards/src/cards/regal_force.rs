use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Draw a card for each green creature you control" (CR 121.1, 608.2h): counted as this ability resolves, the Force
/// itself among them if it is still there; "green" is read through the words of its text (CR 612.2).
fn draw_a_card_for_each_green_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.has(green))
        .count();
    g.draw(item.controller, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_a_card_for_each_green_creature_you_control,
        "When this creature enters, draw a card for each green creature you control.",
    )],
    ..oracle::REGAL_FORCE
};
