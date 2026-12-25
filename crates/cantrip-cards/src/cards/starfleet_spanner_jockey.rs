use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "As long as you've cast a noncreature spell this turn, this creature can attack as though it didn't have defender"
/// (CR 702.3b, 609.4, 601.2a): only this creature, and only for a noncreature spell its own controller cast this turn -
/// nobody else's counts. It keeps defender for everything else.
fn may_attack_after_a_noncreature_spell(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && history::cast_a_noncreature_spell_this_turn(q.history(), asker.controller)
}

pub static CARD: CardDef = CardDef {
    attacks_despite_defender: &[may_attack_after_a_noncreature_spell],
    ..oracle::STARFLEET_SPANNER_JOCKEY
};
