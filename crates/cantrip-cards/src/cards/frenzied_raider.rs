use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you activate a boast ability" (CR 702.142a, 602.2, 603.2): of any permanent, as it is activated, so the trigger comes
/// even if the boast ability is countered.
fn you_activate_a_boast_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, def) = triggers::activation(q, event)?;
    if player == me.controller && def.boast { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_activate_a_boast_ability),
        effects::plus_one_counter_on_this,
        "Whenever you activate a boast ability, put a +1/+1 counter on this creature.",
    )],
    ..oracle::FRENZIED_RAIDER
};
