use cantrip_api::*;
use cantrip_mechanics::{triggers, typecycling};
use cantrip_oracle as oracle;

const PAY_FIVE_TO_STUN: Question = Question::new(
    "TapAndStunOpponentsCreatures",
    "pay {cost} to tap and stun the creatures your opponents control?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "You may pay {5}. If you do, tap all creatures your opponents control, then put a stun counter on each of those creatures." The payment
/// is asked of the controller as the ability resolves (CR 608.2d, 118.12). The creatures are those the opponents control then, all tapped
/// together and each given its stun counter together (CR 101.4, 122.1d).
fn pay_to_tap_and_stun(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{5}"), &PAY_FIVE_TO_STUN)? {
        return Ok(());
    }
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .collect();
    g.tap_together(&creatures);
    let puts: Vec<(ObjectId, CounterKind, i32)> = creatures.into_iter().map(|creature| (creature, CounterKind::Stun, 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            pay_to_tap_and_stun,
            "When Monstrosity of the Lake enters, you may pay {5}. If you do, tap all creatures your opponents control, then put a stun counter on each of those creatures. (If a permanent with a stun counter would become untapped, remove one from it instead.)",
        ),
        typecycling::ability(
            Subtype::Island,
            mana("{2}"),
            "Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)",
        ),
    ],
    ..oracle::MONSTROSITY_OF_THE_LAKE
};
