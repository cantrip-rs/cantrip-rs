use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, targets};
use cantrip_oracle as oracle;

/// "Rhonas can't attack unless you control another creature with power 4 or greater." (CR 508.1c): asked of Rhonas as attackers are
/// declared; once declared it stays attacking (CR 506.4).
fn attack_rule(q: &dyn Query, asker: &Asker, attacker: ObjectId, _defender: Target) -> bool {
    attacker != asker.source || ferocious::you_control_another(q, asker.controller, asker.source)
}

/// "Rhonas can't block unless you control another creature with power 4 or greater." (CR 509.1b): read as blockers are declared.
fn block_rule(q: &dyn Query, source: ObjectId, blocker: ObjectId, _attacker: ObjectId) -> bool {
    blocker != source || ferocious::you_control_another(q, q.controller(source), source)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attack_rule],
    block_rules: &[block_rule],
    abilities: &[ability(
        cost("{2}{G}"),
        |g, item| effects::target_creature_gets_and_gains_all(g, item, 2, 0, &[Keyword::Trample]),
        "{2}{G}: Another target creature gets +2/+0 and gains trample until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::RHONAS_THE_INDOMITABLE
};
