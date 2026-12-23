use cantrip_api::*;
use cantrip_mechanics::{effects, encore, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+2 and gain trample until end of turn" (CR 611.2c): the creatures on the battlefield as it
/// resolves, this one among them.
fn creatures_you_control_get_plus_two_and_gain_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_and_trample_creatures_you_control(g, item, 2, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            creatures_you_control_get_plus_two_and_gain_trample,
            "When this creature enters, creatures you control get +2/+2 and gain trample until end of turn.",
        ),
        encore::ability(
            mana("{7}{G}{G}"),
            "Encore {7}{G}{G} ({7}{G}{G}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::JUBILATION
};
