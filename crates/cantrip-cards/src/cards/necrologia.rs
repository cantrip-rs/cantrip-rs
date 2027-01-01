use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Cast this spell only during your end step." (CR 601.3, 513)
fn during_your_end_step(q: &dyn Query, asker: &Asker) -> bool {
    let turn = &q.state().turn;
    turn.active == asker.controller && turn.step() == Step::End
}

/// "As an additional cost to cast this spell, pay X life." (CR 601.2b, 601.2h, 119.4) "Draw X cards." (CR 107.3a, 121.1)
pub static CARD: CardDef = CardDef {
    cast_only_if: Some(during_your_end_step),
    additional_cost: Some(cantrip_api::pay_x_life()),
    spell: spell(&[], |g, item| effects::draw(g, item, item.x)),
    ..oracle::NECROLOGIA
};
