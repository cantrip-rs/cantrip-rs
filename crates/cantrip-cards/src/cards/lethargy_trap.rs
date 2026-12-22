use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Attacking creatures get -3/-0 until end of turn." (CR 611.2c): every attacking creature, of every player, as it is when this
/// resolves.
fn attacking_creatures_get_minus_3_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::attacking_creatures_get(g, item.object, -3, 0);
    Ok(())
}

/// "If three or more creatures are attacking" (CR 506.4): the attackers of every player, as they are now.
fn three_or_more_creatures_are_attacking(q: &dyn Query, _: &Asker) -> bool {
    q.state().attackers.len() >= 3
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], attacking_creatures_get_minus_3_0),
    ways: &[way(cost("{U}"), ZoneKind::Hand, "Pay {U}").condition(three_or_more_creatures_are_attacking)],
    ..oracle::LETHARGY_TRAP
};
