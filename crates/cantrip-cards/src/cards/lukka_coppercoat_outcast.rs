use cantrip_api::*;
use cantrip_mechanics::{fight, library, targets, top_of_library};
use cantrip_oracle as oracle;

/// +1: "Exile the top three cards of your library. Creature cards exiled this way gain 'You may cast this card from exile as long as
/// you control a Lukka planeswalker.'" (CR 113.6e, 601.3): a creature card then in exile, for its own costs and at its own times,
/// whichever Lukka is controlled as it is cast.
fn exile_three_and_cast_the_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 3);
    let exiled = g.exile_all(&top);
    g.end_sentence();
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).is(CardType::Creature) {
            g.allow_play(card, you, PlayGrant { when: Some(PlayCondition::ControlsSubtype(Subtype::Lukka)), ..PlayGrant::CAST });
        }
    }
    Ok(())
}

/// −2: "Exile target creature you control, then reveal cards from the top of your library until you reveal a creature card with greater
/// mana value. Put that card onto the battlefield and the rest on the bottom of your library in a random order." (CR 701.20a, 202.3):
/// greater than the exiled creature's mana value as it last was on the battlefield (CR 608.2h). An illegal target is no exile and
/// no reveal (CR 608.2b); with no such card the whole library is revealed and put back in a random order.
fn exile_then_reveal_a_greater_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(creature);
    g.exile_all(&[creature]);
    let greater = |q: &dyn Query, card: ObjectId| q.chars(card).is(CardType::Creature) && q.mana_value(card) > mana_value;
    let (found, rest) = library::reveal_until(g, you, &greater);
    g.end_sentence();
    if let Some(card) = found {
        g.put_onto_battlefield(card, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

/// −7: "Each creature you control deals damage equal to its power to each opponent." (CR 120.2b, 608.2h): each creature is the source
/// of its own damage, all of it dealt at once (CR 120.4).
fn your_creatures_deal_their_power_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let mut damage: Vec<(ObjectId, Target, u32)> = Vec::new();
    for creature in creatures {
        let power = fight::damage_equal_to_power(g, creature);
        damage.extend(g.state().opponents(item.controller).map(|p| (creature, Target::Player(p), power)));
    }
    g.damage_together(&damage);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            exile_three_and_cast_the_creatures,
            "+1: Exile the top three cards of your library. Creature cards exiled this way gain \"You may cast this card from exile as long as you control a Lukka planeswalker.\"",
        ),
        ability(
            loyalty(-2),
            exile_then_reveal_a_greater_one,
            "\u{2212}2: Exile target creature you control, then reveal cards from the top of your library until you reveal a creature card with greater mana value. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(
            loyalty(-7),
            your_creatures_deal_their_power_to_each_opponent,
            "\u{2212}7: Each creature you control deals damage equal to its power to each opponent.",
        ),
    ],
    ..oracle::LUKKA_COPPERCOAT_OUTCAST
};
