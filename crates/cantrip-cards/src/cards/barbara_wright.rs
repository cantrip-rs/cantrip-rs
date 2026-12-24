use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Sagas you control" (CR 613.1f, 205.3h): the Sagas its controller controls as the earlier layers made them.
/// One about to enter under that player's control is among them, judged as it would exist on the battlefield (CR 614.12), so
/// its controller chooses the chapter it starts on (CR 702.155b, 715.3b).
fn sagas_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(affected) == q.controller(source) && so_far.has_subtype(Subtype::Saga)
}

/// "Have read ahead" (CR 702.155a).
fn have_read_ahead(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::ReadAhead);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, sagas_you_control, have_read_ahead, "History Teacher \u{2014} Sagas you control have read ahead.")],
    ..oracle::BARBARA_WRIGHT
};
