use cantrip_api::*;
use cantrip_mechanics::{choose, combat};
use cantrip_oracle as oracle;

/// "As Pramikon enters, choose left or right" (CR 614.12a, 607.2d).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

fn attack_only_the_nearest_opponent(q: &dyn Query, asker: &Asker, attacker: ObjectId, attacked: Target) -> bool {
    combat::attack_only_the_nearest_opponent(q, asker, &CARD, attacker, attacked)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Left", "Right"],
    attack_rules: &[attack_only_the_nearest_opponent],
    ..oracle::PRAMIKON_SKY_RAMPART
};
