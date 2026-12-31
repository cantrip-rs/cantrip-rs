use cantrip_api::*;
use cantrip_mechanics::{fight, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature or planeswalker you don't control. If you
/// control an Eldrazi, you gain 3 life." (CR 120.3, 608.2b, 608.2c): with one target illegal no damage is dealt, and the life is
/// still gained (the ruling); with both, the spell doesn't resolve. The Eldrazi is asked for as it resolves.
fn assault(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::first_target_bites_second(g, item)?;
    g.end_sentence();
    let eldrazi = g.words(item.object).subtype(Subtype::Eldrazi);
    if permanents_with_subtype_you_control(g, item.controller, eldrazi) > 0 {
        g.gain_life(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS], assault),
    ..oracle::HORRIFIC_ASSAULT
};
