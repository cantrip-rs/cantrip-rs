use cantrip_api::*;
use cantrip_mechanics::{
    attach::{attached_to_it, tap_attached},
    targets,
    triggers::THIS_ENTERS,
};
use cantrip_oracle as oracle;

/// "When this Aura enters, tap enchanted creature, then proliferate." (CR 701.26a, 701.34a, 608.2c): the creature is the one the
/// Aura is attached to as this resolves, or was last attached to (CR 608.2h), and proliferating follows whatever was tapped.
fn tap_it_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tap_attached(g, item);
    g.end_sentence();
    g.proliferate(item.controller, item.object)
}

/// "Enchant creature. ... Enchanted creature doesn't untap during its controller's untap step." (CR 303.4, 502.3)
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, tap_it_then_proliferate, "When this Aura enters, tap enchanted creature, then proliferate.")],
    untap_bans: &[attached_to_it],
    ..oracle::MESMERIZING_DOSE
};
