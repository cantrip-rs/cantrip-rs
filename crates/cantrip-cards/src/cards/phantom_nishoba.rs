use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

// "This creature enters with seven +1/+1 counters on it." (CR 122.1, 614.1c): the counters are placed as it enters, so it is a 7/7.
// "Whenever this creature deals damage, you gain that much life." (CR 603.2, 120.1): any damage it deals, combat or not, summed per event.
// "If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature." is the shared prevention.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<7>),
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_matched_damage_life,
        "Whenever this creature deals damage, you gain that much life.",
    )
    .sums_per_subject()
    .damage_amount()],
    preventions: &[prevention::ALL_DAMAGE_TO_THIS_AND_REMOVE_A_PLUS_ONE_COUNTER],
    ..oracle::PHANTOM_NISHOBA
};
