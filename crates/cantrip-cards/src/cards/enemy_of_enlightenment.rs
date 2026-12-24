use cantrip_api::*;
use cantrip_mechanics::{effects, statics::itself, triggers};
use cantrip_oracle as oracle;

/// "This creature gets -1/-1 for each card in your opponents' hands" (CR 613.4c, layer 7c): the cards of every player other than
/// its controller, counted whenever characteristics are computed, so the count follows the hands as they change. Its controller's
/// own hand is not counted.
fn minus_one_minus_one_per_card_in_opponents_hands(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let controller = state.obj(source).controller;
    let n = state.apnap().filter(|&p| p != controller).map(|p| state.zone(Zone::hand(p)).len()).sum::<usize>() as i32;
    chars.power = chars.power.map(|v| v - n);
    chars.toughness = chars.toughness.map(|v| v - n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        minus_one_minus_one_per_card_in_opponents_hands,
        "This creature gets -1/-1 for each card in your opponents' hands.",
    )],
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::each_player_discards_a_card, "At the beginning of your upkeep, each player discards a card.")],
    ..oracle::ENEMY_OF_ENLIGHTENMENT
};
