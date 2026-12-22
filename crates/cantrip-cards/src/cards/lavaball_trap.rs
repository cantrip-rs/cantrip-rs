use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy two target lands. Lavaball Trap deals 4 damage to each creature." (CR 701.8a, 608.2c): the two lands still legal are
/// destroyed, then the damage is dealt to each creature on the battlefield.
fn destroy_two_lands_then_damage_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_each_target(g, item)?;
    effects::damage_each_creature(g, item, 4);
    Ok(())
}

/// "If an opponent had two or more lands enter the battlefield under their control this turn" (CR 118.9): the lands an opponent
/// put onto the battlefield this turn; the caster's own lands do not count.
fn an_opponent_had_two_lands_enter_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let history = q.history();
    q.state()
        .opponents_ever(asker.controller)
        .any(|opponent| history.entered().filter(|e| e.controller == opponent && e.is(CardType::Land)).count() >= 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND.between(2, 2)], destroy_two_lands_then_damage_each_creature),
    ways: &[way(cost("{3}{R}{R}"), ZoneKind::Hand, "Pay {3}{R}{R}").condition(an_opponent_had_two_lands_enter_this_turn)],
    ..oracle::LAVABALL_TRAP
};
