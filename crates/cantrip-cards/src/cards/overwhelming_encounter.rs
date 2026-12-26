use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control gain vigilance and trample until end of turn. Roll a d20." 1—9 creatures you control get +2/+2 until end
/// of turn; 10—19 put two +1/+1 counters on each creature you control; 20 put four.
fn overwhelming_encounter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Vigilance, Keyword::Trample]).0 }>(g, item)?;
    match g.roll_die(item.controller, 20).result {
        1..=9 => {
            effects::pump_creatures_you_control(g, item, 2, 2);
        }
        10..=19 => {
            effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
        }
        20 => {
            effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 4);
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], overwhelming_encounter),
    ..oracle::OVERWHELMING_ENCOUNTER
};
