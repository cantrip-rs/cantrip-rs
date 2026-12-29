use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Power is equal to 1 plus the number of card types among cards in your opponents' graveyards" (CR 604.3, 205.2a): all
/// their graveyards together, each card type once; "your" is its controller, its owner off the battlefield (CR 108.4a).
fn power(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = state.obj(source).controller;
    let mut seen = TypeSet::NONE;
    for player in state.opponents(you) {
        for card in state.graveyard_cards(player) {
            for t in q.chars(card).types.iter() {
                seen = seen.with(t);
            }
        }
    }
    chars.power = Some(1 + seen.iter().count() as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::PtDefine, power, "This creature's power is equal to 1 plus the number of card types among cards in your opponents' graveyards.").lost_pt(1, 3)],
    ..oracle::NIGHTHAWK_SCAVENGER
};
