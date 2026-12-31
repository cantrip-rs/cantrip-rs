use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "As long as you've cast an instant or sorcery spell this turn, this creature can attack as though it didn't have defender."
/// (CR 702.3b, 601.2a, 609.4): only this creature, and only for an instant or sorcery spell its own controller cast this turn,
/// however it ended up - nobody else's counts. It keeps defender for everything else.
fn may_attack_after_an_instant_or_sorcery_spell(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && history::instants_and_sorceries_cast_this_turn(q, asker.controller) > 0
}

pub static CARD: CardDef = CardDef {
    attacks_despite_defender: &[may_attack_after_an_instant_or_sorcery_spell],
    ..oracle::PISTON_FIST_CYCLOPS
};
