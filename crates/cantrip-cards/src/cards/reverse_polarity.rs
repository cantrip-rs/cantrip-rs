use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Gain twice the damage dealt to you this turn by artifact permanents (CR 109.2, 119.3).
fn gain_x_life_where_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let q: &dyn Query = g;
    let damage: u32 = q.history().damage_dealt()
        .filter(|d| d.target == Target::Player(item.controller)
            && prevention::is_a_permanent_as_a_source(q, d.source)
            && d.chars(q).is(CardType::Artifact))
        .map(|d| d.amount)
        .sum();
    g.gain_life(item.controller, (damage * 2) as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_x_life_where_x),
    ..oracle::REVERSE_POLARITY
};
