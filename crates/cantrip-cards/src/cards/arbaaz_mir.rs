use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Arbaaz Mir or another nontoken historic permanent you control enters" (CR 603.6a, 700.6): "nontoken" and
/// "historic" qualify only the other permanent, so Arbaaz as a token or a copy triggers for itself; once for one object.
fn this_or_another_nontoken_historic_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && !q.obj(*new).token
                && triggers::is_historic(q, *new) =>
        {
            Fired::PLAIN
        }
        _ => None,
    })
}

/// "Arbaaz Mir deals 1 damage to each opponent and you gain 1 life."
fn deal_1_to_each_opponent_and_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_historic_permanent_you_control_enters),
        deal_1_to_each_opponent_and_gain_1,
        "Whenever Arbaaz Mir or another nontoken historic permanent you control enters, Arbaaz Mir deals 1 damage to each opponent and you gain 1 life.",
    )],
    ..oracle::ARBAAZ_MIR
};
