use cantrip_api::*;
use cantrip_mechanics::{escape, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card in your graveyard that's an artifact or that has mana value 3 or less" (CR 115.1, 202.3).
fn artifact_or_small_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact) || q.mana_value(id) <= 3)
}

/// "Gains escape until end of turn" (CR 702.138a): the card's delayed ability 0.
fn it_gains_escape(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    escape::first_target_gains_it(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        it_gains_escape,
        "Whenever Desdemona attacks, target creature card in your graveyard that's an artifact or that has mana value 3 or less gains escape until end of turn. The escape cost is equal to its mana cost plus exile two other cards from your graveyard.",
    )
    .targets(&[target(artifact_or_small_creature_card_in_your_graveyard)])],
    delayed: &[escape::given::<2>()],
    lasting_ways: &[escape::given_way::<2>()],
    ..oracle::DESDEMONA_FREEDOMS_EDGE
};
