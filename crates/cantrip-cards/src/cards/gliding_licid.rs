use cantrip_api::*;
use cantrip_mechanics::{attach, licid, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{U}"),
            "{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect.",
        ),
    ],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_flying, "Enchanted creature has flying.")],
    delayed: &[licid::pay_to_end(cost("{U}"), "You may pay {U} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::GLIDING_LICID
};
