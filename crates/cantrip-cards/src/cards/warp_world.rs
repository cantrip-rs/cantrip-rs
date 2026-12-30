use cantrip_api::*;
use cantrip_mechanics::{library, players, top_of_library};
use cantrip_oracle as oracle;

/// Those of `revealed` still in the library they were revealed from: what went onto the battlefield is another object (CR 400.7).
fn in_library(g: &dyn Game, revealed: &[(ObjectId, PlayerId)]) -> Vec<(ObjectId, PlayerId)> {
    revealed.iter().copied().filter(|&(card, p)| is_live(g, card) && g.obj(card).zone == Zone::library(p)).collect()
}

/// "Each player puts all [such] cards revealed this way onto the battlefield": the ones still in the library, together.
fn put_onto_battlefield(g: &mut dyn Game, revealed: &[(ObjectId, PlayerId)], wanted: fn(&Chars) -> bool) -> Result<(), Suspend> {
    let entering: Vec<(ObjectId, PlayerId)> = in_library(g, revealed).into_iter().filter(|&(card, _)| wanted(&g.chars(card))).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

/// Every player does each step before anyone does the next (CR 101.4, 608.2c): all shuffle, all reveal, the artifacts, creatures and
/// lands enter together, then the enchantments - an Aura may enchant only what is there by then, chosen in turn order - and then the
/// rest go to the bottom, each player ordering theirs. "That many" is the number of permanents the player owned, tokens and any that
/// went elsewhere instead among them (the rulings).
fn warp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let permanents = g.state().battlefield().to_vec();
    let owned: Vec<(PlayerId, usize)> =
        order.iter().map(|&p| (p, permanents.iter().filter(|&&id| g.obj(id).owner == p).count())).collect();
    g.put_into_library(&permanents, LibraryPlace::ShuffledIn);
    for &(player, count) in &owned {
        if count == 0 {
            g.shuffle(player);
        }
    }
    g.end_sentence();
    let mut revealed: Vec<(ObjectId, PlayerId)> = Vec::new();
    for &(player, count) in &owned {
        let cards = top_of_library(g, player, count);
        g.reveal(player, &cards);
        revealed.extend(cards.into_iter().map(|card| (card, player)));
    }
    g.end_sentence();
    put_onto_battlefield(g, &revealed, |c| c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Land))?;
    g.end_sentence();
    put_onto_battlefield(g, &revealed, |c| c.is(CardType::Enchantment))?;
    g.end_sentence();
    players::each_in_turn(g, &order, |g, player| {
        let rest: Vec<ObjectId> = in_library(g, &revealed).into_iter().filter(|&(_, p)| p == player).map(|(card, _)| card).collect();
        let bottom = library::ask_library_order(g, player, item.object, &rest, DestinationKind::LibraryBottom)?;
        g.arrange_library(player, &[], &bottom);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[], warp), ..oracle::WARP_WORLD };
