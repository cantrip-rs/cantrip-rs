use cantrip_api::*;
use cantrip_mechanics::library::exile_top_may_play;
use cantrip_mechanics::{history, mana, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each 1 life your opponents have lost this turn." (CR 601.2f, 118.7a): counted as the cost
/// is determined, and never off a hybrid symbol.
fn costs_less_for_life_lost(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(history::life_lost_by_opponents_this_turn(q.state(), q.history(), player))
}

/// "Target opponent exiles the top three cards of their library. Until the end of your next turn, you may play those cards. If you
/// cast a spell this way, mana of any type can be spent to cast it." (CR 305.1, 601.3, 609.4b).
fn insight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let grant = PlayGrant { lands: true, any_type: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    exile_top_may_play(g, opponent, 3, item.controller, grant);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Black, Color::Red]), "{T}: Add {B} or {R}.")],
    ..oracle::SANGUINE_MORASS
};

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[costs_less_for_life_lost],
    spell: spell(&[targets::OPPONENT], insight),
    back: Some(&BACK),
    ..oracle::BLOODSOAKED_INSIGHT
};
