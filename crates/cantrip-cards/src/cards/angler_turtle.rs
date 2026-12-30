use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures your opponents control attack each combat if able." (CR 508.1d): a rule of the Turtle's and no ability the creatures
/// have (CR 613.11), so one that has lost all its abilities must attack too.
fn an_opponent_controls_it(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.controller(creature) != asker.controller
}

pub static CARD: CardDef = CardDef { attack_requirements: &[an_opponent_controls_it], ..oracle::ANGLER_TURTLE };
