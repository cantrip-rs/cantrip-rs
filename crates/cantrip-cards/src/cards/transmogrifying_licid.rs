use cantrip_api::*;
use cantrip_mechanics::{attach, licid, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{1}"),
            "{1}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {1} to end this effect.",
        ),
    ],
    statics: &[
        static_ability(
            Layer::Type,
            attach::attached_object,
            statics::artifact_too,
            "Enchanted creature gets +1/+1 and is an artifact in addition to its other types.",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<1, 1>,
            "Enchanted creature gets +1/+1 and is an artifact in addition to its other types.",
        )
        .continues(),
    ],
    delayed: &[licid::pay_to_end(cost("{1}"), "You may pay {1} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::TRANSMOGRIFYING_LICID
};
