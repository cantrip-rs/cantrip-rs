use cantrip_api::*;
use cantrip_mechanics::{attach, licid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{W}"),
            "{W}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {W} to end this effect.",
        ),
    ],
    attack_rules: &[attach::enchanted_creature_cant_attack],
    delayed: &[licid::pay_to_end(cost("{W}"), "You may pay {W} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::CALMING_LICID
};
