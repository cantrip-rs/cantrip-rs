use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Protection from each mana value among artifacts you control" (CR 702.16a, 202.3): the mana value of every artifact Rebbec's
/// controller controls, each artifact's own included, worked out again as they come and go; an {X} in a cost there is 0 (CR 202.3e).
fn protection_from_each_mana_value_among_your_artifacts(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    for &id in q.state().battlefield() {
        let theirs = q.chars(id);
        if q.controller(id) == you && theirs.is(CardType::Artifact) {
            chars.protect_from_mana_values(ManaValueSet::of(q.mana_value(id, &theirs)));
        }
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_artifacts,
        protection_from_each_mana_value_among_your_artifacts,
        "Artifacts you control have protection from each mana value among artifacts you control.",
    )],
    ..oracle::REBBEC_ARCHITECT_OF_ASCENSION
};
