use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Gain control of enchanted permanent until end of turn. Untap that permanent. It gains haste until end of turn." (CR 303.4, 611.2a,
/// 702.10): the permanent this Aura is attached to as the ability resolves, or was as it left the battlefield (CR 608.2h).
fn take_enchanted_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(enchanted) = g.obj(item.object).attached_to {
        effects::gain_control_of_untap_haste(g, item, enchanted, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        take_enchanted_permanent,
        "When this Aura enters and at the beginning of your upkeep, gain control of enchanted permanent until end of turn. Untap that permanent. It gains haste until end of turn.",
    )],
    ..oracle::FRENZIED_FUGUE
};
