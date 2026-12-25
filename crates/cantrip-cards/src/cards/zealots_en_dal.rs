use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If all nonland permanents you control are white" (CR 603.4, 105.2c): an intervening-if on your upkeep trigger, checked when it
/// triggers and when it resolves. Every nonland permanent you control has white among its colours (a permanent that is white and
/// another colour is white too); a land is not counted. The colour is read through this card's words (CR 612.2).
fn all_nonland_permanents_you_control_are_white(q: &dyn Query, asker: &Asker) -> bool {
    let white = q.words(asker.source).color(Color::White);
    q.permanents_of(asker.controller).into_iter().all(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Land) || chars.colors.has(white)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::gain_one_life,
        "At the beginning of your upkeep, if all nonland permanents you control are white, you gain 1 life.",
    )
    .condition(all_nonland_permanents_you_control_are_white)],
    ..oracle::ZEALOTS_EN_DAL
};
