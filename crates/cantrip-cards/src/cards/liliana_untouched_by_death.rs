use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, permanents_with_subtype_you_control, pump, targets};
use cantrip_oracle as oracle;

/// +1: "Mill three cards. If at least one Zombie card is milled this way, each opponent loses 2 life and you gain 2 life." (CR
/// 701.17a): a Zombie card of any card type, once however many there are.
fn mill_and_drain_for_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill_result(item.controller, 3).milled;
    g.end_sentence();
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    if milled.iter().any(|&card| g.chars(card).has_subtype(zombie)) {
        effects::each_opponent_loses_life_you_gain_life::<2>(g, item)?;
    }
    Ok(())
}

/// −2: "Target creature gets -X/-X until end of turn, where X is the number of Zombies you control." (CR 608.2h): counted as this
/// resolves; every permanent of that type counts.
fn minus_your_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let x = permanents_with_subtype_you_control(&*g, item.controller, zombie) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

/// −3: "You may cast Zombie spells from your graveyard this turn." (CR 601.3, 611.2a): any number, cards put there later in the turn
/// too (the ruling). This is the cost of a Zombie card in the player's own graveyard, as it would be cast (CR 601.3e): "Zombie" as
/// Liliana's text had the word as her ability resolved (CR 612.2). A card with no mana cost can't be cast for it (CR 118.6).
fn a_zombie_card(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let c = q.chars(card);
    if player != asker.controller || !c.has_subtype(q.words(asker.source).subtype(Subtype::Zombie)) {
        return None;
    }
    let def = q.card(c.card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            mill_and_drain_for_a_zombie,
            "+1: Mill three cards. If at least one Zombie card is milled this way, each opponent loses 2 life and you gain 2 life.",
        ),
        ability(loyalty(-2), minus_your_zombies, "\u{2212}2: Target creature gets -X/-X until end of turn, where X is the number of Zombies you control.")
            .targets(&[targets::CREATURE]),
        ability(loyalty(-3), cast_from_your_graveyard::until_end_of_turn_by_the_first_lasting_way, "\u{2212}3: You may cast Zombie spells from your graveyard this turn."),
    ],
    lasting_ways: &[GrantedWay {
        text: "You may cast Zombie spells from your graveyard this turn.",
        cost: a_zombie_card,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::LILIANA_UNTOUCHED_BY_DEATH
};
