use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, targets};
use cantrip_oracle as oracle;

/// "Rhonas can't attack ... unless you control another creature with power 4 or greater." (CR 508.1c): asked as attackers are
/// declared only, so an attack already made stands (the rulings).
fn attack_rule(q: &dyn Query, asker: &Asker, attacker: ObjectId, _defender: Target) -> bool {
    attacker != asker.source || ferocious::you_control_another(q, asker.controller, asker.source)
}

/// "... or block ..." (CR 509.1b): asked as blockers are declared.
fn block_rule(q: &dyn Query, source: ObjectId, blocker: ObjectId, _attacker: ObjectId) -> bool {
    blocker != source || ferocious::you_control_another(q, q.controller(source), source)
}

/// Deathtouch and indestructible are read from its JSON. "{2}{G}: Another target creature gets +2/+0 and gains trample until end
/// of turn." (CR 115.1, 613.4c, 514.2)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}"),
        effects::target_creature_gets_and_gains_trample::<2, 0>,
        "{2}{G}: Another target creature gets +2/+0 and gains trample until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    attack_rules: &[attack_rule],
    block_rules: &[block_rule],
    ..oracle::RHONAS_THE_INDOMITABLE
};
