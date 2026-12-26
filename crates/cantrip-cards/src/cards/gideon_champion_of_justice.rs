use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "+1: Put a loyalty counter on Gideon for each creature target opponent controls." Counted as it resolves (CR 608.2h), on top of
/// the cost's one.
fn loyalty_for_each_creature_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        effects::loyalty_counter_on_this_for_each_creature_controlled_by(g, item, opponent);
    }
    Ok(())
}

/// "0: Until end of turn, Gideon becomes a Human Soldier creature with power and toughness each equal to the number of loyalty
/// counters on him and gains indestructible." The number is read once, as the ability resolves (CR 608.2h); a counter put on or
/// taken off him later that turn changes neither.
fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let size = g.obj(item.object).counters(CounterKind::Loyalty);
    let keywords = Keywords::of(&[Keyword::Indestructible]);
    effects::planeswalker_becomes_creature_preventing_damage(g, item, (size, size), None, &[Subtype::Human, Subtype::Soldier], keywords, 0);
    Ok(())
}

/// "−15: Exile all other permanents." (CR 406.2, 101.4): every player's, lands and tokens included, at once.
fn exile_all_other_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| id != item.object).collect();
    g.exile_all(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), loyalty_for_each_creature_of_target, "+1: Put a loyalty counter on Gideon for each creature target opponent controls.")
            .targets(&[targets::OPPONENT]),
        ability(
            loyalty(0),
            becomes_a_creature,
            "0: Until end of turn, Gideon becomes a Human Soldier creature with power and toughness each equal to the number of loyalty counters on him and gains indestructible. He's still a planeswalker. Prevent all damage that would be dealt to him this turn.",
        ),
        ability(loyalty(-15), exile_all_other_permanents, "\u{2212}15: Exile all other permanents."),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to him this turn.")],
    ..oracle::GIDEON_CHAMPION_OF_JUSTICE
};
