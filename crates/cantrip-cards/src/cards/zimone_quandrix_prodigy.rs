use cantrip_api::*;
use cantrip_mechanics::{effects, hand};
use cantrip_oracle as oracle;

/// "{1}, {T}: You may put a land card from your hand onto the battlefield tapped" (CR 602.2, 614.1c): a land put tapped, not played, so
/// it uses no land play (CR 305.4). Nothing is put if the player declines or holds no land.
fn put_a_land_from_hand_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield_tapped(g, item.controller, item.object, |g, c| g.chars(c).is(CardType::Land))?;
    Ok(())
}

/// "{4}, {T}: Draw a card. If you control eight or more lands, draw two cards instead" (CR 121.1): the number of lands is counted as the
/// ability resolves, the lands its controller controls then.
fn draw_a_card_or_two_with_eight_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).count();
    effects::draw(g, item, if lands >= 8 { 2 } else { 1 })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}, {T}"),
            put_a_land_from_hand_tapped,
            "{1}, {T}: You may put a land card from your hand onto the battlefield tapped.",
        ),
        ability(
            cost("{4}, {T}"),
            draw_a_card_or_two_with_eight_lands,
            "{4}, {T}: Draw a card. If you control eight or more lands, draw two cards instead.",
        ),
    ],
    ..oracle::ZIMONE_QUANDRIX_PRODIGY
};
