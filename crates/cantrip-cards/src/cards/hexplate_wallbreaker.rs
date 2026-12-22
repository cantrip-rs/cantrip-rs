use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects::untap_attackers_and_add_a_combat_phase;
use cantrip_mechanics::history::first_combat_phase_of_the_turn;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        for_mirrodin::TRIGGER,
        equip(mana("{3}{R}"), "Equip {3}{R}"),
        triggered(
            EQUIPPED_CREATURE_ATTACKS,
            untap_attackers_and_add_a_combat_phase,
            "Whenever equipped creature attacks, if it's the first combat phase of the turn, untap each attacking creature. After this phase, there is an additional combat phase.",
        )
        .condition(first_combat_phase_of_the_turn),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2.")],
    ..oracle::HEXPLATE_WALLBREAKER
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
