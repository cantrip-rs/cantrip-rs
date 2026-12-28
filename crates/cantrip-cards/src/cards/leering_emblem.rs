use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_CAST_A_SPELL;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_CAST_A_SPELL,
            effects::attached_creature_gets::<2, 2>,
            "Whenever you cast a spell, equipped creature gets +2/+2 until end of turn.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::LEERING_EMBLEM
};
