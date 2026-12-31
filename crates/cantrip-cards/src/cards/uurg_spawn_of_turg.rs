use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Uurg's power is equal to the number of land cards in your graveyard." (CR 208.2a, 604.3): a characteristic-defining ability in
/// layer 7a that works in every zone; off the battlefield "your" is the card's owner (CR 109.5), the controller the engine keeps.
fn power_is_land_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    chars.power = Some(q.state().graveyard_cards(you).filter(|&card| q.chars(card).is(CardType::Land)).count() as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_land_cards_in_your_graveyard,
        "Uurg's power is equal to the number of land cards in your graveyard.",
    )
    .lost_pt(0, 5)],
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, |g, item| effects::surveil(g, item, 1), "At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)"),
        ability(cost("{B}{G}").and(sacrifice(1, targets::filters::land)), |g, item| effects::gain_life(g, item, 2), "{B}{G}, Sacrifice a land: You gain 2 life."),
    ],
    ..oracle::UURG_SPAWN_OF_TURG
};
