use cantrip_api::*;
use cantrip_mechanics::{choose, players, tokens};
use cantrip_oracle as oracle;

/// "Starting with you, each player may pay any amount of life. Repeat this process until no one pays life. Each player creates a
/// 1/1 black Rat creature token for each 1 life they paid this way." (CR 119.4, 101.4): rounds in turn order from the caster,
/// each payment its own loss of life made at once, ending after a whole round in which no one pays; then all the tokens enter
/// together (the rulings). No one pays more life than they have (CR 119.4).
fn plague_of_vermin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut paid: Vec<(PlayerId, u32)> = order.iter().map(|&p| (p, 0)).collect();
    loop {
        let mut anyone = false;
        players::each_in_turn(g, &order, |g, player| {
            let most = g.payable_resolution_life(player);
            let amount = choose::number(g, player, item.object, 0, most, "Pay life")?;
            if amount > 0 {
                g.pay_life(player, amount);
                paid.iter_mut().filter(|(p, _)| *p == player).for_each(|(_, total)| *total += amount);
                anyone = true;
            }
            Ok(())
        })?;
        if !anyone {
            break;
        }
    }
    let rat = g.card_id(&tokens::RAT);
    let mut rats = Vec::new();
    for (player, total) in paid {
        if players::reached(g, player) {
            rats.extend((0..total).map(|_| (rat, player)));
        }
    }
    g.create_tokens_together(&rats)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], plague_of_vermin), ..oracle::PLAGUE_OF_VERMIN };

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
