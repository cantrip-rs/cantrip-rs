use cantrip_api::*;
use cantrip_mechanics::{attach, licid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{R}"),
            "{R}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {R} to end this effect.",
        ),
    ],
    block_rules: &[attach::enchanted_creature_cant_block],
    delayed: &[licid::pay_to_end(cost("{R}"), "You may pay {R} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::CONVULSING_LICID
};
