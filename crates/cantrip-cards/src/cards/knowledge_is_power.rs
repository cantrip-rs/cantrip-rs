use cantrip_api::*;
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

/// "Creatures you control get +X/+X, where X is the number of cards you've drawn this turn" (CR 613.4c, layer 7c): X is the number of
/// cards the source's controller has drawn this turn (CR 109.5), read from the history as the layers ask, so the bonus grows with each
/// draw and drops to zero when the turn ends (CR 514.2).
fn plus_x_plus_x_per_card_you_drew_this_turn(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = view.state().obj(source).controller;
    let n = view.history().drawn(you) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Creatures you control get +X/+X, where X is the number of cards you've drawn this turn." One static ability (CR 604.1) in layer 7c
/// (CR 613.4c), for as long as Knowledge Is Power is on the battlefield (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_creatures, plus_x_plus_x_per_card_you_drew_this_turn, "Creatures you control get +X/+X, where X is the number of cards you've drawn this turn.")],
    ..oracle::KNOWLEDGE_IS_POWER
};
