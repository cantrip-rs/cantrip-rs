use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Draw a card for each black creature your opponents control" (CR 121.1, 608.2h): counted as this ability resolves,
/// "black" read through the words of its text (CR 612.2).
fn draw_a_card_for_each_black_creature_your_opponents_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let black = g.words(item.object).color(Color::Black);
    let count = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.has(black))
        .count();
    g.draw(item.controller, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_a_card_for_each_black_creature_your_opponents_control,
        "When this creature enters, draw a card for each black creature your opponents control.",
    )],
    ..oracle::PYGMY_KAVU
};
