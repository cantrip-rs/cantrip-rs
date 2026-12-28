use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets};
use cantrip_oracle as oracle;

const DESTROY: Question = Question::new("DestroyEquipment", "destroy all Equipment attached to that creature?", "Chosen as the spell resolves", "Destroy", "Don't destroy");

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If it's equipped, you
/// may destroy all Equipment attached to that creature." (CR 613.1b, 611.2a, 701.8a, 702.10): the control, untap and haste are the
/// shared effect. Then, if the creature has Equipment attached, whoever controls it, the caster may destroy all of it at once.
/// Nothing at all if the target is no longer legal (CR 608.2b).
fn awaken_the_sleeper(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = effects::gain_control_untap_haste(g, item) else { return Ok(()) };
    g.end_sentence();
    let equipment = attach::equipment_attached_to(g, creature);
    if equipment.is_empty() {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DESTROY))? {
        g.destroy_all(&equipment);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], awaken_the_sleeper), ..oracle::AWAKEN_THE_SLEEPER };
