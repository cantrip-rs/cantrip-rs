use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "Weird Insight — When this creature dies, roll a d20. 1—9 You draw a card and you lose 1 life. 10—19 You draw two cards and
/// you lose 2 life. 20 You draw seven cards and you lose 7 life." The roll is the controller's (CR 706.2); the draw comes before
/// the life loss (CR 119.3), and a library that runs out under the draw does not stop the life loss (CR 121.4).
fn weird_insight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::draw_a_card_and_lose_1_life(g, item),
        10..=19 => effects::draw_two_cards_and_lose_2_life(g, item),
        20 => {
            effects::draw(g, item, 7)?;
            g.lose_life(item.controller, 7);
            Ok(())
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        weird_insight,
        "Weird Insight \u{2014} When this creature dies, roll a d20. 1\u{2014}9 | You draw a card and you lose 1 life. 10\u{2014}19 | You draw two cards and you lose 2 life. 20 | You draw seven cards and you lose 7 life.",
    )],
    ..oracle::NOTHIC
};
