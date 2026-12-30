use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "During your turn, commanders you control have indestructible." (CR 903.3, 702.12b, 613.1f): every commander permanent the
/// controller controls, whoever owns it (the ruling).
fn your_commanders_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    q.state().turn.active == you && q.state().obj(affected).commander && q.controller(affected) == you
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_commanders_during_your_turn,
        statics::have_indestructible,
        "During your turn, commanders you control have indestructible.",
    )],
    ..oracle::ANARA_WOLVID_FAMILIAR
};
