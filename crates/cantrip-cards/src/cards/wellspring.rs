use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Gain control of enchanted land until end of turn" (CR 613.1b, 611.2a): the land the Aura is attached to as the ability resolves,
/// or was attached to as it left (CR 608.2h). The effect lasts the turn even if the Aura leaves (the card's ruling).
fn gain_control_of_enchanted_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(land) = g.obj(item.object).attached_to {
        g.gain_control(item.object, land, item.controller, Duration::EndOfTurn);
    }
    Ok(())
}

/// "Untap enchanted land. You gain control of that land until end of turn." (CR 608.2c): two instructions, the untap first.
fn untap_and_gain_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::untap_enchanted(g, item)?;
    g.end_sentence();
    gain_control_of_enchanted_land(g, item)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[
        triggered(triggers::THIS_ENTERS, gain_control_of_enchanted_land, "When this Aura enters, gain control of enchanted land until end of turn."),
        triggered(
            triggers::YOUR_UPKEEP,
            untap_and_gain_control,
            "At the beginning of your upkeep, untap enchanted land. You gain control of that land until end of turn.",
        ),
    ],
    ..oracle::WELLSPRING
};
