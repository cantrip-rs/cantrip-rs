use cantrip_api::*;
use cantrip_mechanics::{greatest_power, tokens};
use cantrip_oracle as oracle;

/// "Create X 1/1 green Saproling creature tokens, where X is the greatest power among creatures you control." (CR 111.1,
/// 608.2h): counted as the spell resolves, a negative greatest power making none (CR 107.1b).
fn saprolings_for_the_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_power::among_creatures_you_control(g, item.controller).max(0) as u32;
    tokens::create(g, item.controller, &tokens::SAPROLING, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], saprolings_for_the_greatest_power), ..oracle::FUNGAL_SPROUTING };

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
