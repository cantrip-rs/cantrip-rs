use cantrip_api::*;
use cantrip_mechanics::{effects, licid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{B}"),
            "{B}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {B} to end this effect.",
        ),
        effects::enchanted_permanents_upkeep_damage::<1>(
            "At the beginning of the upkeep of enchanted creature's controller, this creature deals 1 damage to that player.",
        ),
    ],
    delayed: &[licid::pay_to_end(cost("{B}"), "You may pay {B} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::LEECHING_LICID
};
