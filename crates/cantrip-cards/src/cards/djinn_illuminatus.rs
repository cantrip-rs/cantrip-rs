use cantrip_api::*;
use cantrip_mechanics::replicate;
use cantrip_mechanics::statics::{grant_delayed_ability, instant_or_sorcery_spell_you_cast};
use cantrip_oracle as oracle;

/// "Each instant and sorcery spell you cast has replicate. The replicate cost is equal to its mana cost." (CR 702.56a, 604.1): a spell
/// with replicate of its own has both, each paid for apart (CR 702.56b), and the X of a replicate cost is the X chosen for the spell
/// (the ruling of 2006-02-01).
pub static CARD: CardDef = CardDef {
    delayed: &[replicate::granted_for_its_mana_cost(
        "The replicate cost is equal to its mana cost. (When you cast it, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        instant_or_sorcery_spell_you_cast,
        grant_delayed_ability,
        "Each instant and sorcery spell you cast has replicate. The replicate cost is equal to its mana cost. (When you cast it, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)",
    )
    .everywhere()],
    ..oracle::DJINN_ILLUMINATUS
};
