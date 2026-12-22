use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "All Sliver creatures have "Whenever this creature is dealt damage, put a +1/+1 counter on it."" (CR 613.1f, 603.2): the
/// trigger's own creature gets the counter, the one that has the ability, every Sliver creature under either controller.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_TAKES_DAMAGE, effects::plus_one_counter_on_this, "Whenever this creature is dealt damage, put a +1/+1 counter on it.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have \"Whenever this creature is dealt damage, put a +1/+1 counter on it.\"",
    )],
    ..oracle::FUNGUS_SLIVER
};
