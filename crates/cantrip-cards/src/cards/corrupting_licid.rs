use cantrip_api::*;
use cantrip_mechanics::{attach, licid, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{B}"),
            "{B}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {B} to end this effect.",
        ),
    ],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_fear, "Enchanted creature has fear.")],
    delayed: &[licid::pay_to_end(cost("{B}"), "You may pay {B} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::CORRUPTING_LICID
};
