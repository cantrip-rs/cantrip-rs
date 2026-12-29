use cantrip_api::*;
use cantrip_mechanics::{effects, mana, statics};
use cantrip_oracle as oracle;

/// "If this card is in your opening hand, you may begin the game with it on the battlefield." (CR 103.6a), "Whenever you tap a
/// creature for mana, add an additional {G}." (CR 106.12a, 605.1b: a triggered mana ability, any mana ability of a creature with
/// {T} in its cost) and "{6}{G}{G}: Put a +1/+1 counter on each creature you control." (CR 122.1a).
pub static CARD: CardDef = CardDef {
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    abilities: &[
        triggered(
            when(EventMask::TAPPED, mana::you_tap_a_creature_for_mana),
            mana::that_player_adds_an_additional::<{ Mana::G as u8 }>,
            "Whenever you tap a creature for mana, add an additional {G}.",
        )
        .mana_ability(TriggeredMana::One(Mana::G)),
        ability(cost("{6}{G}{G}"), effects::plus_one_counter_on_each_creature_you_control, "{6}{G}{G}: Put a +1/+1 counter on each creature you control."),
    ],
    ..oracle::LEYLINE_OF_ABUNDANCE
};
