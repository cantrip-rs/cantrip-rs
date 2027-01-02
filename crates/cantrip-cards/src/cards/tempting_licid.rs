use cantrip_api::*;
use cantrip_mechanics::{attach, licid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{G}"),
            "{G}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {G} to end this effect.",
        ),
    ],
    block_requirements: &[attach::creatures_able_to_block_enchanted_creature_do_so],
    delayed: &[licid::pay_to_end(cost("{G}"), "You may pay {G} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::TEMPTING_LICID
};
