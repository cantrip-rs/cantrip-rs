use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +2/+0 and gains first strike and haste until end of turn" (CR 611.2a): one instruction.
fn this_gets_and_gains_first_strike_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::this_gets::<2, 0>(g, item)?;
        if g.is_on_battlefield(item.object) {
            effects::this_gains_until_end_of_turn(g, item, Keyword::FirstStrike)?;
            effects::this_gains_until_end_of_turn(g, item, Keyword::Haste)?;
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
        this_gets_and_gains_first_strike_and_haste,
        "Whenever a creature an opponent controls dies, this creature gets +2/+0 and gains first strike and haste until end of turn.",
    )],
    ..oracle::ALTAC_BLOODSEEKER
};
