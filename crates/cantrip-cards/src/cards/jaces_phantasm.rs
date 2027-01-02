use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "As long as an opponent has ten or more cards in their graveyard" (CR 604.1, 613.4c): any one opponent, asked continuously, and
/// once however many of them do (the rulings).
fn itself_while_an_opponent_has_ten(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    statics::itself(q, source, affected, so_far) && state.opponents(state.obj(source).controller).any(|p| state.graveyard_cards(p).count() >= 10)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_while_an_opponent_has_ten,
        statics::plus_pt::<4, 4>,
        "This creature gets +4/+4 as long as an opponent has ten or more cards in their graveyard.",
    )],
    ..oracle::JACES_PHANTASM
};
