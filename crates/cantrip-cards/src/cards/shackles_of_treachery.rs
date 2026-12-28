use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipment attached to it": an Equipment attached to the creature this ability is on (CR 701.3), named as the ability is put
/// on the stack. The creature is the source of the granted ability, so the filter reads it from the asker.
fn equipment_attached_to_it(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if attach::equipment_attached_to(q, asker.source).contains(&id))
}
const EQUIPMENT_ATTACHED_TO_IT: TargetSpec = target(equipment_attached_to_it);

/// "Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and \"Whenever this
/// creature deals damage, destroy target Equipment attached to it.\"" The steal, untap and haste are the shared effect (CR 613.1b,
/// 701.26); the granted ability is the one delayed ability of this card, given to the creature until end of turn (CR 611.2a),
/// which triggers once for all the damage the creature deals at the same time (CR 510.2, 603.2c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_haste_and_grant_until_end_of_turn::<0>),
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::destroy_first_target,
        "Whenever this creature deals damage, destroy target Equipment attached to it.",
    )
    .sums_per_subject()
    .targets(&[EQUIPMENT_ATTACHED_TO_IT])],
    ..oracle::SHACKLES_OF_TREACHERY
};
