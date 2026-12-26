use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

/// "As long as this creature is monstrous, it can attack as though it didn't have defender" (CR 702.3b, 609.4): this creature alone,
/// whatever it attacks, and only while it is monstrous. It keeps defender otherwise.
fn may_attack_while_monstrous(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && q.state().obj(creature).marks.monstrous
}

const TEXT: &str = "{10}: Monstrosity 10. (If this creature isn't monstrous, put ten +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{10}"), monstrosity::monstrosity_of_this::<10>, TEXT)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_trample,
        "As long as this creature is monstrous, it has trample and can attack as though it didn't have defender.",
    )],
    attacks_despite_defender: &[may_attack_while_monstrous],
    ..oracle::COLOSSUS_OF_AKROS
};
