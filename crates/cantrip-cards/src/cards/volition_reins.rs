use cantrip_api::*;
use cantrip_mechanics::{attach, attach::attached_object, targets, triggers};
use cantrip_oracle as oracle;

/// "if enchanted permanent is tapped" (CR 603.4): an intervening "if", asked as this Aura enters - the ability does not trigger over an
/// untapped permanent - and again as the ability resolves, of the permanent this Aura last enchanted if it has left (CR 608.2h).
fn enchanted_permanent_is_tapped(q: &dyn Query, asker: &Asker) -> bool {
    q.last_attached_to(asker.source).is_some_and(|enchanted| q.obj(enchanted).tapped)
}

/// "Enchant permanent" (CR 303.4a) and "You control enchanted permanent." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        attach::untap_enchanted,
        "When this Aura enters, if enchanted permanent is tapped, untap it.",
    )
    .condition(enchanted_permanent_is_tapped)],
    statics: &[control_changing(attached_object, "You control enchanted permanent.")],
    ..oracle::VOLITION_REINS
};
