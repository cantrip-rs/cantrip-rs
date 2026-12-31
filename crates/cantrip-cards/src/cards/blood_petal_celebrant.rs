use cantrip_api::*;
use cantrip_mechanics::statics::{have_first_strike, itself_while_attacking};
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When this creature dies, create a Blood token." (CR 700.4, 111.10g) The death trigger looks back at the creature as it was on the
/// battlefield (CR 603.10a); the Blood token is created under the ability's controller as it resolves.
/// "This creature has first strike as long as it's attacking." (CR 506.4, 604.1, 613.1f) The shared predicate holds only while it is
/// among the attackers, so it deals no first-strike damage while blocking.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, |g, item| tokens::create_blood(g, item.controller),"When this creature dies, create a Blood token.")],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_attacking,
        have_first_strike,
        "This creature has first strike as long as it's attacking.",
    )],
    ..oracle::BLOOD_PETAL_CELEBRANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
