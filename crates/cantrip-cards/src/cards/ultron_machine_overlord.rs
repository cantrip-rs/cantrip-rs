use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other Robots and Constructs you control" (CR 205.3m, 612.2): every other permanent of its controller that the earlier layers
/// made a Robot or a Construct, once however many of the two it is, the words read through this card's text.
fn other_robots_and_constructs(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    affected != source
        && (so_far.has_subtype(words.subtype(Subtype::Robot)) || so_far.has_subtype(words.subtype(Subtype::Construct)))
        && q.controller(affected) == q.controller(source)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_robots_and_constructs, statics::plus_pt::<2, 2>, "Other Robots and Constructs you control get +2/+2.")],
    ..oracle::ULTRON_MACHINE_OVERLORD
};
