use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Artifact spells you cast have convoke" (CR 702.51a, 601.2f-h), as Fallaji Wayfarer's grant: any spell this creature's
/// controller casts that is an artifact, judged on its characteristics as it is cast.
fn artifact_spells_you_cast_have_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && q.chars(spell).is(CardType::Artifact) {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

pub static CARD: CardDef = CardDef {
    grants_pay_with: &[artifact_spells_you_cast_have_convoke],
    ..oracle::CHIEF_ENGINEER
};
