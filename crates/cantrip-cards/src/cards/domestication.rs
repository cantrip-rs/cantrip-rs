use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "if enchanted creature's power is 4 or greater" (CR 603.4): an intervening "if" about the creature this Aura is attached to, asked as
/// the end step begins and again as the ability resolves. A creature that is gone has no power to count.
fn enchanted_creature_power_is_4_or_more(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).attached_to.is_some_and(|creature| q.chars(creature).power.is_some_and(|power| power >= 4))
}

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached. "At the beginning of your end step, if enchanted creature's power is 4 or greater, sacrifice this
/// Aura." (CR 603.4, 701.21a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::sacrifice_self,
        "At the beginning of your end step, if enchanted creature's power is 4 or greater, sacrifice this Aura.",
    )
    .condition(enchanted_creature_power_is_4_or_more)],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::DOMESTICATION
};
