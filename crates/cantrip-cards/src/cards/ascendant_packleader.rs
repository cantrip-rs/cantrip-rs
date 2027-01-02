use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_CAST_A_SPELL_WITH_MANA_VALUE_4_OR_GREATER;
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it if you control a permanent with mana value 4 or greater." (CR 614.1c,
/// 614.12): judged as it enters, of the permanents already there, so one entering with it isn't seen (the ruling, 2021-11-19).
fn counter_if_you_control_a_big_permanent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if g.permanents_of(entering.controller).into_iter().any(|id| g.mana_value(id) >= 4) {
        entering.counters[CounterKind::PlusOne as usize] += 1;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(counter_if_you_control_a_big_permanent),
    abilities: &[triggered(
        YOU_CAST_A_SPELL_WITH_MANA_VALUE_4_OR_GREATER,
        effects::plus_one_counter_on_this,
        "Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature.",
    )],
    ..oracle::ASCENDANT_PACKLEADER
};
