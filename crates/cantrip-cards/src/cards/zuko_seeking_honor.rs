use cantrip_api::*;
use cantrip_mechanics::{effects, firebending, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, Zuko gains first strike until end of turn." (CR 603.2, 611.2a, 702.7a) and "Whenever Zuko
/// deals combat damage to a player, put a +1/+1 counter on him." (CR 510.2, 603.2). Firebending 1 is the shared helper.
pub static CARD: CardDef = CardDef {
    abilities: &[
        firebending::trigger::<1>("Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)"),
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            effects::this_gains_first_strike,
            "Whenever you cast a noncreature spell, Zuko gains first strike until end of turn.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::plus_one_counter_on_this,
            "Whenever Zuko deals combat damage to a player, put a +1/+1 counter on him.",
        ),
    ],
    ..oracle::ZUKO_SEEKING_HONOR
};
