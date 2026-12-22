use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES};
use cantrip_oracle as oracle;

/// "All Sliver creatures have "Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
/// creature."" (CR 603.2, 603.10a). The trigger reads damage by the creature that has it (`history::was_dealt_damage_by_this_turn`),
/// so a creature that was dealt damage by another Sliver does not count.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
        effects::plus_one_counter_on_this,
        "Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have \"Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.\"",
    )],
    ..oracle::VAMPIRIC_SLIVER
};
