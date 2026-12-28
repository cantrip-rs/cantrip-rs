use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::your_of_subtype;
use cantrip_oracle as oracle;

/// "During your turn, Allies you control" (CR 604.1, 613.1f): every Ally permanent of the source's controller, creature or
/// not, only while it is that player's turn.
fn your_allies_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.state().turn.active && your_of_subtype::<{ lands::sub(Subtype::Ally) }>(q, source, affected, so_far)
}

/// "... have double strike and lifelink" (CR 702.4, 702.15): one effect.
fn have_double_strike_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::DoubleStrike).with(Keyword::Lifelink);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_allies_during_your_turn,
        have_double_strike_and_lifelink,
        "During your turn, Allies you control have double strike and lifelink.",
    )],
    ..oracle::SOKKAS_CHARGE
};
