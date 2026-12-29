use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Nonartifact spells you cast have improvise." (CR 702.126a, 601.2f-h): a spell that `caster`, the controller of this, casts
/// and that is not an artifact spell, judged on the spell's characteristics as it is cast. It is a static ability (CR 113.6), so
/// the spell has improvise only while this is on the battlefield; an opponent's spells get nothing.
fn nonartifact_improvise(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && !q.chars(spell).is(CardType::Artifact) {
        PayWith { improvise: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

pub static CARD: CardDef = CardDef { grants_pay_with: &[nonartifact_improvise], ..oracle::INSPIRING_STATUARY };
