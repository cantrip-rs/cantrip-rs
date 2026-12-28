use cantrip_api::*;
use cantrip_mechanics::{effects, fabricate, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

/// "You may have other attacking creatures get +X/+X until end of turn, where X is this creature's power." X is read as the
/// trigger resolves (CR 608.2h); the other attackers are those attacking as it resolves, whoever controls them (CR 611.2c).
fn may_other_attackers_get_x_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let x = targets::power_or_last_known(g, item.object).max(0);
    let source = item.object;
    effects::pump_creatures_where(g, source, |g, id| id != source && g.is_attacking(id), x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        fabricate::TRIGGER_2,
        triggered(
            triggers::THIS_ATTACKS,
            may_other_attackers_get_x_power,
            "Whenever this creature attacks, you may have other attacking creatures get +X/+X until end of turn, where X is this creature's power.",
        ),
    ],
    ..oracle::CULTIVATOR_OF_BLADES
};
