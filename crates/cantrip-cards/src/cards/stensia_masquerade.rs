use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Madness {2}{R} (CR 702.35): the core discards it into exile and offers the cast.
    madness: Some(mana("{2}{R}")),
    statics: &[static_ability(
        Layer::Ability,
        statics::attacking_creatures_you_control,
        statics::have_first_strike,
        "Attacking creatures you control have first strike.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deals_combat_damage_to_player_about_it::<{ lands::sub(Subtype::Vampire) }>),
        effects::plus_one_counter_on_that_permanent,
        "Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it.",
    )],
    ..oracle::STENSIA_MASQUERADE
};
