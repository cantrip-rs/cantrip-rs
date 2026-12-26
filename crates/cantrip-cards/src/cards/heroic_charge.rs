use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+1 until end of turn. If this spell was kicked, those creatures also gain trample until end of
/// turn." Only the creatures its controller controls as it resolves (CR 611.2c). "Those creatures" are the same ones: nothing can
/// come or go between the two sentences.
fn heroic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_you_control(g, item, 2, 1);
    if item.kicked > 0 {
        g.end_sentence();
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{R}")),
    spell: spell(&[], heroic),
    ..oracle::HEROIC_CHARGE
};
