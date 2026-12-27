use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Creatures you control gain protection from black until end of turn" (CR 611.2c, 702.16a): the Vanguard too, if it is still there,
/// and no creature that arrives later. The color is read through the Vanguard's own text (CR 612.1).
fn creatures_you_control_gain_protection_from_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let black = g.words(item.object).color(Color::Black);
    effects::creatures_you_control_where_gain_protection(g, item, ColorSet::of(black), |_, _| true);
    Ok(())
}

/// The ability must be there as the Vanguard enters: whether it triggers is judged just after the event, with the continuous effects
/// that apply then (CR 603.6a, 603.10), so a seventh card that comes later triggers nothing. Once triggered, it is on the stack
/// apart from its source and resolves though the threshold is lost (CR 113.7a).
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_ENTERS,
        creatures_you_control_gain_protection_from_black,
        "When this creature enters, creatures you control gain protection from black until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        grant_delayed_ability,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature has \"When this creature enters, creatures you control gain protection from black until end of turn.\"",
    )],
    ..oracle::TEROHS_VANGUARD
};
