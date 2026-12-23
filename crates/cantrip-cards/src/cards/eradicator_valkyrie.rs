use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{boast, each_opponent_sacrifices};
use cantrip_oracle as oracle;

/// A creature or a planeswalker on the battlefield (CR 701.21a).
fn creature_or_planeswalker(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker)
}

/// "Each opponent sacrifices a creature or planeswalker." (CR 701.21a): each opponent chooses, in turn order (CR 101.4).
fn each_opponent_sacrifices_a_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, creature_or_planeswalker)
}

pub static CARD: CardDef = CardDef {
    // The content JSON's "Hexproof" is replaced: "hexproof from planeswalkers" (CR 702.11d) is only the planeswalker part.
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Lifelink]),
    hexproof_from: HexproofFrom::card_type(CardType::Planeswalker),
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{B}, Sacrifice a creature: Each opponent sacrifices a creature or planeswalker. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{B}").and(sacrifice(1, filters::creature)),
        &[],
        each_opponent_sacrifices_a_creature_or_planeswalker,
    )],
    ..oracle::ERADICATOR_VALKYRIE
};
