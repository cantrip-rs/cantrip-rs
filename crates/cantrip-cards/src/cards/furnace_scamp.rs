use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SacrificeForDamage",
    "sacrifice this creature to deal 3 damage to that player?",
    "Chosen as Furnace Scamp's ability resolves",
    "Sacrifice",
    "Don't",
);

/// "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, this creature deals 3 damage to
/// that player." The choice is made as the ability resolves (CR 608.2d), and is not offered when its controller can't sacrifice
/// the Scamp: gone, or another player's now (CR 701.21a). The damage is dealt by the Scamp as it last existed on the battlefield
/// (CR 113.7a, 608.2h), so it still deals the 3 after the sacrifice.
fn sacrifice_to_deal_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Target::Player(player) = item.subject else { return Ok(()) };
    if g.can_sacrifice(you, item.object)
        && ask_may(g, you, item.object, Purpose::Ask(&ASK))?
        && !g.sacrifice(you, &[item.object]).is_empty()
    {
        g.damage(item.object, Target::Player(player), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        sacrifice_to_deal_three,
        "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, this creature deals 3 damage to that player.",
    )],
    ..oracle::FURNACE_SCAMP
};
