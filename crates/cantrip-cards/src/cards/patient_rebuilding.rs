use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, target opponent mills three cards, then you draw a card for each land card put into their
/// graveyard this way." (CR 701.17a, 701.17c, 121.1). `Game::mill` returns the cards that went to a graveyard or, by a
/// replacement, to another public zone instead, so only those now in the target's graveyard and land cards count; you draw for each.
fn mill_three_then_draw_a_card_for_each_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let milled = g.mill(opponent, 3);
    let lands = milled.iter().filter(|&&c| g.obj(c).zone.kind() == ZoneKind::Graveyard && g.chars(c).is(CardType::Land)).count();
    effects::draw(g, item, lands as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        mill_three_then_draw_a_card_for_each_land,
        "At the beginning of your upkeep, target opponent mills three cards, then you draw a card for each land card put into their graveyard this way.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::PATIENT_REBUILDING
};
