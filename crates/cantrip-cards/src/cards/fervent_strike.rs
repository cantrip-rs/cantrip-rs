use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains first strike and haste until end of turn." (CR 611.2a, 613.1f): one sentence, so one
/// instruction; the keywords are granted with the pump and last the turn (CR 611.2c).
fn pump_and_gain_first_strike_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_all(g, item, 1, 0, &[Keyword::FirstStrike, Keyword::Haste])
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_and_gain_first_strike_and_haste),
    ..oracle::FERVENT_STRIKE
};
