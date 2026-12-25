use cantrip_api::*;
use cantrip_oracle as oracle;

/// How many opponents have a life total less than half their starting life total (strictly: 2 x life < starting life, so exactly
/// half is not less than half). Each opponent is judged on its own starting life total, asked again whenever characteristics are
/// computed (CR 103.4, 611.3a).
fn opponents_below_half(q: &dyn LayerQuery, source: ObjectId) -> usize {
    let state = q.state();
    let you = state.obj(source).controller;
    state.opponents(you).filter(|&p| {
        let player = state.player(p);
        2 * player.life < player.starting_life
    }).count()
}

/// "Anya gets +3/+3 for each opponent whose life total is less than half their starting life total" (CR 613.4c, layer 7c).
fn plus_three_for_each_opponent_below_half(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = 3 * opponents_below_half(q, source) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "As long as an opponent's life total is less than half their starting life total, Anya has indestructible" (CR 702.12):
/// only Anya itself, and only while the condition holds.
fn itself_while_an_opponent_is_below_half(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && opponents_below_half(q, source) > 0
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, cantrip_mechanics::statics::itself, plus_three_for_each_opponent_below_half, "Anya gets +3/+3 for each opponent whose life total is less than half their starting life total."),
        static_ability(Layer::Ability, itself_while_an_opponent_is_below_half, cantrip_mechanics::statics::have_indestructible, "As long as an opponent's life total is less than half their starting life total, Anya has indestructible."),
    ],
    ..oracle::ANYA_MERCILESS_ANGEL
};
