use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw a card for each experience counter you have, then discard a card. Atreus deals 2 damage to each opponent." (CR 122.1,
/// 608.2h): counted as the ability resolves; with none it draws nothing and still discards.
fn draw_discard_and_deal_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let experience = g.state().player(item.controller).experience();
    effects::player_draws_then_discards(g, item.controller, item.object, experience, 1)?;
    g.end_sentence();
    effects::damage_each_opponent(g, item, 2);
    Ok(())
}

/// Reach is a core keyword (CR 702.17). "Partner—Father & son" is deck construction only (CR 702.124i).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        draw_discard_and_deal_two,
        "{3}, {T}: Draw a card for each experience counter you have, then discard a card. Atreus deals 2 damage to each opponent.",
    )],
    ..oracle::ATREUS_IMPULSIVE_SON
};
