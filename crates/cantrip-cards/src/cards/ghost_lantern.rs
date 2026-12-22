use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{effects, targets, triggers::CREATURE_YOU_CONTROL_DIES};
use cantrip_oracle as oracle;

/// The Adventure, Bind Spirit (an instant): "Return target creature card from your graveyard to your hand."
pub static BIND_SPIRIT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ..oracle::BIND_SPIRIT
};

/// Whenever a creature you control dies: a +1/+1 counter on the equipped creature, not optional, and nothing when it is unattached.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_YOU_CONTROL_DIES,
            effects::plus_one_counter_on_equipped_creature,
            "Whenever a creature you control dies, put a +1/+1 counter on equipped creature.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    adventure: Some(&BIND_SPIRIT),
    ..oracle::GHOST_LANTERN
};

pub static EXTRA: &[&CardDef] = &[&BIND_SPIRIT];
