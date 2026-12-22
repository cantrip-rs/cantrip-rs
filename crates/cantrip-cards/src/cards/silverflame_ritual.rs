use cantrip_api::*;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control." (CR 122.1)
///
/// "Adamant — If at least three white mana was spent to cast this spell, creatures you control gain vigilance until end of turn."
/// (CR 207.2c, 611.2c): those its controller controls as it resolves, none that enters later.
fn counters_then_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_creature_you_control(g, item)?;
    if spent::three::<{ Mana::W as u8 }>(g, item.object) {
        effects::creatures_you_control_gain(g, item, &[Keyword::Vigilance]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], counters_then_vigilance), ..oracle::SILVERFLAME_RITUAL };
