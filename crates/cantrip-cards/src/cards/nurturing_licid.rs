use cantrip_api::*;
use cantrip_mechanics::{licid, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{G}"),
            "{G}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {G} to end this effect.",
        ),
        ability(cost("{G}"), regenerate::enchanted_creature, "{G}: Regenerate enchanted creature."),
    ],
    delayed: &[licid::pay_to_end(cost("{G}"), "You may pay {G} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::NURTURING_LICID
};
