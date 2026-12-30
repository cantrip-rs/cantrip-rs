use cantrip_api::*;
use cantrip_mechanics::{domain, effects};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Until end of turn, creatures you control gain trample and get +1/+1 for each basic land type among lands you control." (CR 611.2, 305.6).
/// The pump and the keyword are one instruction, so the state triggers judge them together (CR 608.2c).
fn creatures_gain_trample_and_get_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    instruction(g, |g| {
        effects::pump_creatures_you_control(g, item, n, n);
        effects::creatures_you_control_gain(g, item, &[Keyword::Trample]);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], creatures_gain_trample_and_get_per_type), ..oracle::TROMP_THE_DOMAINS };
