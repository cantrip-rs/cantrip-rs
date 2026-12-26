use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+1 until end of turn. If this spell was kicked, instead creatures you control get +2/+2 and
/// gain first strike until end of turn." Only the creatures on the battlefield as it resolves (CR 611.2c).
fn bold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::creatures_you_control_get_and_gain::<2, 2, { Keywords::of(&[Keyword::FirstStrike]).0 }>(g, item)
    } else {
        effects::pump_creatures_you_control(g, item, 1, 1);
        Ok(())
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{W}")),
    spell: spell(&[], bold),
    ..oracle::BOLD_DEFENSE
};
