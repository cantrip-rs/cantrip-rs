use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, targets};
use cantrip_oracle as oracle;

/// "Target creature gains double strike until end of turn. Ferocious - That creature also gains trample until end of turn if you
/// control a creature with power 4 or greater." (CR 611.2a, 207.2c, 608.2c): asked as the spell resolves and not again, the
/// target itself counting if it is yours and big enough.
fn double_strike_and_trample_if_ferocious(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::DoubleStrike);
    g.end_sentence();
    if ferocious::you_control(g, item.controller) {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], double_strike_and_trample_if_ferocious), ..oracle::TEMUR_BATTLE_RAGE };
