use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Draw seven cards" (CR 121.2).
fn draw_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 7)
}

/// "Each opponent's maximum hand size is reduced by seven" (CR 402.2, 613.11). Flash is printed.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_END_STEP, draw_seven, "At the beginning of your end step, draw seven cards.")],
    play_rules: &[statics::each_opponents_maximum_hand_size_is_reduced_by(7)],
    ..oracle::JIN_GITAXIAS_CORE_AUGUR
};
