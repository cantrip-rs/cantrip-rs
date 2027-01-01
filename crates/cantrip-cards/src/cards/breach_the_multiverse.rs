use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Each player mills ten cards. For each player, choose a creature or planeswalker card in that player's graveyard. Put those
/// cards onto the battlefield under your control. Then each creature you control becomes a Phyrexian in addition to its other
/// types." Every player mills together (CR 701.17a); then you choose, for each player in turn order from you, one creature or
/// planeswalker card in that player's graveyard, and those cards enter under your control. Then each creature you control gains
/// the Phyrexian creature type in addition to its other types (CR 613.1d), the cards that entered included.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let players: Vec<PlayerId> = g.state().turn_order_from(you).collect();
    let mills: Vec<(PlayerId, u32)> = players.iter().map(|&p| (p, 10)).collect();
    g.mill_together(&mills);
    let mut chosen = Vec::new();
    for &player in &players {
        let among: Vec<ObjectId> = g
            .state()
            .graveyard_cards(player)
            .filter(|&id| g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker))
            .collect();
        if among.is_empty() {
            continue;
        }
        chosen.extend(choose::select_whether_or_not_it_can_enter(g, you, item.object, Purpose::PutOntoBattlefield, among, select::cards(select::exactly(1)))?);
    }
    let placed: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&placed)?;
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let phyrexian = g.words(item.object).subtype(Subtype::Phyrexian);
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::AddSubtype(phyrexian), Duration::Indefinite);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BREACH_THE_MULTIVERSE };
