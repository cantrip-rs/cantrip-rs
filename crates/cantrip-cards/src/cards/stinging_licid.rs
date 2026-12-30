use cantrip_api::*;
use cantrip_mechanics::{effects, licid, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{1}{U}"),
            "{1}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect.",
        ),
        triggered(
            triggers::ATTACHED_PERMANENT_BECOMES_TAPPED,
            effects::ping_subject_controller::<2>,
            "Whenever enchanted creature becomes tapped, this creature deals 2 damage to that creature's controller.",
        ),
    ],
    delayed: &[licid::pay_to_end(cost("{U}"), "You may pay {U} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::STINGING_LICID
};
