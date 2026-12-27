use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Choose a color. Creatures you control gain protection from the chosen color until end of turn." (CR 611.2a, 702.16a): the
/// color is chosen as the ability resolves (CR 608.2d), and every creature the controller controls then gains it.
fn creatures_you_control_gain_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain_protection_from_chosen_color(g, item, None)
}

pub static CARD: CardDef = CardDef {
    // It functions only in its owner's graveyard (CR 113.6m), and the ability is activated from there (CR 602.1).
    abilities: &[ability(
        cost("{2}{W}"),
        creatures_you_control_gain_protection,
        "{2}{W}: Choose a color. Creatures you control gain protection from the chosen color until end of turn. Activate only if this card is in your graveyard.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::GLORY
};
