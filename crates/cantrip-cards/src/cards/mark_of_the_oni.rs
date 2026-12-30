use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "if you control no Demons" (CR 603.4): an intervening "if" of the Aura's controller, asked as the end step begins and again as the
/// ability resolves.
fn you_control_no_demons(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Demon)))
}

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached. "At the beginning of the end step, if you control no Demons, sacrifice this Aura." (CR 603.4,
/// 701.21a): the trigger is at every end step and sacrifices the Aura only if the Aura's controller controls no Demons.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::sacrifice_self,
        "At the beginning of the end step, if you control no Demons, sacrifice this Aura.",
    )
    .condition(you_control_no_demons)],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::MARK_OF_THE_ONI
};
