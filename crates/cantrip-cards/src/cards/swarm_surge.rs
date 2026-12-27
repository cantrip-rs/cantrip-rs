use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+0 until end of turn. Colorless creatures you control also gain first strike until end of turn"
/// (CR 611.2c, 105.2c): the creatures you control as it resolves get +2/+0; of them, the colorless ones gain first strike.
fn pump_and_first_strike_for_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = Vec::new();
    instruction(g, |g| creatures = effects::pump_creatures_you_control(g, item, 2, 0));
    g.end_sentence();
    instruction(g, |g| {
        for id in creatures {
            if g.chars(id).colors.is_empty() {
                effects::gain_until_end_of_turn(g, item.object, id, Keyword::FirstStrike);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[], pump_and_first_strike_for_colorless),
    ..oracle::SWARM_SURGE
};
