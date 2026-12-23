use cantrip_api::*;
use cantrip_mechanics::tokens::{self, THOPTER};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of opponents you have" (CR 121.1, 608.2c): the number is counted as the trigger resolves, one
/// card for each other player still in the game (the same count as Glory to the Empire's Klingon tokens).
fn draw_one_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    g.draw(item.controller, opponents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, draw_one_for_each_opponent, "When this creature enters, draw cards equal to the number of opponents you have."),
        ability(cost("{3}{U}"), tokens::create_a_thopter, "{3}{U}: Create a 1/1 colorless Thopter artifact creature token with flying."),
    ],
    ..oracle::INSPIRED_SPHINX
};

pub static EXTRA: &[&CardDef] = &[&THOPTER];
