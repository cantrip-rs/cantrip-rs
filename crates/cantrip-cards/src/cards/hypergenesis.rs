use cantrip_api::*;
use cantrip_mechanics::{choose, select, suspend};
use cantrip_oracle as oracle;

/// "Starting with you, each player may put an artifact, creature, enchantment, or land card from their hand onto the battlefield.
/// Repeat this process until no one puts a card onto the battlefield." (CR 608.2c): the Eureka loop with the four card types
/// of Hypergenesis, one card each per round, repeated while anyone put one in.
fn put_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<_> = g.state().turn_order_from(item.controller).collect();
    loop {
        let mut entered = false;
        for &player in &players {
            let cards = g.state().zone(Zone::hand(player)).iter().copied()
                .filter(|&id| !g.obj(id).token && !g.obj(id).card_copy)
                .collect();
            let chosen = choose::select(
                g, player, item.object, Purpose::PutOntoBattlefield, cards,
                select::Selection::of(select::up_to(1), &[select::ARTIFACT_CREATURE_ENCHANTMENT_OR_LAND]).called("artifact, creature, enchantment, or land"),
            )?;
            if let Some(&card) = chosen.first() {
                let moved = g.put_onto_battlefield_by(card, player, false, player)?;
                entered |= g.obj(moved).zone.is(ZoneKind::Battlefield);
            }
        }
        g.end_sentence();
        if !entered { break; }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], put_permanents),
    abilities: &[suspend::ability(mana("{1}{G}{G}"), "Suspend 3\u{2014}{1}{G}{G}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{G}{G}") }),
    ..oracle::HYPERGENESIS
};
