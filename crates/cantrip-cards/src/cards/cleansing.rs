use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// Each player may pay 1 life for each land; the lands no one paid for are destroyed (CR 101.4, 118.12a, 701.8a). A land a player has
/// paid for is still offered to those after them, as the rulings of Rhystic Cave and Argothian Wurm say of the same words.
fn cleanse_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<_> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let players: Vec<_> = g.state().apnap().collect();
    let mut payments = Vec::new();
    // Each player chooses knowing which lands those before chose (CR 101.4b); the payments and destruction come after.
    players::each_in_turn(g, &players, |g, player| {
        let most = g.payable_resolution_life(player);
        if most == 0 || lands.is_empty() { return Ok(()); }
        let rule = select::cards(select::up_to(most)).called("lands to pay 1 life for");
        let chosen = choose::select(g, player, item.object, Purpose::Choose, lands.clone(), rule)?;
        payments.extend(chosen.iter().map(|&land| (player, 1, land)));
        Ok(())
    })?;
    g.pay_life_with_permanents(item.object, &lands, &payments);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], cleanse_lands),
    ..oracle::CLEANSING
};
