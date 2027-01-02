use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Commanders you control" (CR 903.3): every commander permanent the controller controls, whoever owns it, creature or not.
fn your_commanders(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(affected).commander && q.controller(affected) == q.controller(source)
}

/// "... have menace and deathtouch" (CR 702.111, 702.2, 613.1f).
fn have_menace_and_deathtouch(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Menace).with(Keyword::Deathtouch);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_commanders, have_menace_and_deathtouch, "Commanders you control have menace and deathtouch.")],
    ..oracle::FALTHIS_SHADOWCAT_FAMILIAR
};
