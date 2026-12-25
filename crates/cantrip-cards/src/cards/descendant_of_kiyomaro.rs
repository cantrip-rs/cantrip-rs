use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::triggers::THIS_DEALS_COMBAT_DAMAGE;
use cantrip_oracle as oracle;

/// "As long as you have more cards in hand than each opponent" (CR 613.1, 604.2): only this creature, and only while its
/// controller's hand is strictly larger than every opponent's hand. Asked again whenever characteristics are computed.
fn itself_while_more_cards_in_hand_than_each_opponent(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if source != affected {
        return false;
    }
    let state = q.state();
    let you = state.obj(source).controller;
    let mine = state.zone(Zone::hand(you)).len();
    state.opponents(you).all(|p| mine > state.zone(Zone::hand(p)).len())
}

pub static CARD: CardDef = CardDef {
    // Once for the damage it deals at one time, however many creatures it is dealt to (CR 510.2, 603.2c).
    delayed: &[triggered(THIS_DEALS_COMBAT_DAMAGE, effects::gain_life_amount::<3>, "Whenever this creature deals combat damage, you gain 3 life.")
        .once_per_batch()],
    statics: &[
        static_ability(
            Layer::Ability,
            itself_while_more_cards_in_hand_than_each_opponent,
            grant_delayed_ability,
            "As long as you have more cards in hand than each opponent, this creature gets +1/+2 and has \"Whenever this creature deals combat damage, you gain 3 life.\"",
        ),
        static_ability(
            Layer::PtModify,
            itself_while_more_cards_in_hand_than_each_opponent,
            plus_pt::<1, 2>,
            "As long as you have more cards in hand than each opponent, this creature gets +1/+2 and has \"Whenever this creature deals combat damage, you gain 3 life.\"",
        )
        .continues(),
    ],
    ..oracle::DESCENDANT_OF_KIYOMARO
};
