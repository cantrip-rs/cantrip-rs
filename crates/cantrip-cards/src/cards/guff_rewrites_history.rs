use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets};
use cantrip_oracle as oracle;

fn nonenchantment_nonland(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    !chars.is(CardType::Enchantment) && !chars.is(CardType::Land)
}

fn your_own(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == asker.controller && nonenchantment_nonland(q, id))
}

fn of_that_opponent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && nonenchantment_nonland(q, id))
}

/// "For each player" is the controller (a target of their own) and each opponent (a target each, in seat order), all of them needed: it can't
/// be cast while one player controls no legal target (CR 601.2c, 601.2e; the ruling of 2018-07-13 on Vaevictis Asmadi, the Dire, which has
/// the same wording: "If any player controls no permanents, Vaevictis's ability won't have sufficient legal targets").
const YOUR_OWN: TargetSpec = target(your_own).labelled("Nonenchantment, nonland permanent you control");
const FOR_EACH_OPPONENT: TargetSpec =
    target(of_that_opponent).between(1, TargetSpec::EACH_OPPONENT).labelled("Nonenchantment, nonland permanent {player} controls");

/// "Those permanents' owners shuffle them into their libraries. Each player who controlled one of those permanents exiles cards from the top
/// of their library until they exile a nonland card, then puts the rest on the bottom of their library in a random order. Each player may
/// cast the nonland card they exiled without paying its mana cost." (CR 608.2b, 608.2g, 701.24, 101.4): the targets still legal are shuffled
/// in together; who controlled one is read before that. The players exile, and then cast, in turn order. A card not cast stays exiled.
fn rewrite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_objects(g, item);
    let controllers: Vec<PlayerId> = chosen.iter().map(|&id| g.controller(id)).collect();
    let players: Vec<PlayerId> = g.state().apnap().filter(|player| controllers.contains(player)).collect();
    g.put_into_library(&chosen, LibraryPlace::ShuffledIn);
    g.end_sentence();
    let mut found: Vec<(PlayerId, ObjectId)> = Vec::new();
    for player in players {
        let (exiled, hit) = library::exile_until_nonland(g, player, None, &|_, _| true);
        let rest: Vec<ObjectId> = exiled.into_iter().filter(|&card| Some(card) != hit).collect();
        library::rest_of_exiled_to_bottom_in_random_order(g, &rest);
        found.extend(hit.map(|card| (player, card)));
    }
    g.end_sentence();
    for (player, card) in found {
        choose::may_cast_free_card(g, player, item.object, card, u32::MAX, Purpose::CastFree)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[YOUR_OWN, FOR_EACH_OPPONENT], rewrite),
    ..oracle::GUFF_REWRITES_HISTORY
};
