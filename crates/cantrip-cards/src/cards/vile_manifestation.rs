use cantrip_api::*;
use cantrip_mechanics::{cycling, statics::itself, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +1/+0 for each card with cycling in your graveyard" (CR 613.4c, layer 7c): the cards that have a cycling
/// ability there (CR 702.29a), typecycling among them (CR 702.29f) and a card that has lost its abilities not.
fn plus_one_plus_zero_per_card_with_cycling_in_your_graveyard(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let n = state.graveyard_cards(state.obj(source).controller).filter(|&card| cycling::has_cycling_in_layers(view, card)).count() as i32;
    chars.power = chars.power.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_plus_zero_per_card_with_cycling_in_your_graveyard,
        "This creature gets +1/+0 for each card with cycling in your graveyard.",
    )],
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::VILE_MANIFESTATION
};
