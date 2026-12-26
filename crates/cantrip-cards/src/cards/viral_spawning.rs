use cantrip_api::*;
use cantrip_mechanics::{flashback, graveyards::this_card_is_in_your_graveyard, players::opponents_with_three_or_more_poison_counters, tokens};
use cantrip_oracle as oracle;

/// The 3/3 green Phyrexian Beast creature token with toxic 1 (CR 111.4, 702.164a).
pub static PHYREXIAN_BEAST: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    toxic: 1,
    text: "Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)",
    ..token!(Phyrexian Beast)
};

fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PHYREXIAN_BEAST, 1)?;
    Ok(())
}

/// "As long as an opponent has three or more poison counters and this card is in your graveyard, it has flashback" (CR 702.34a, 604.1):
/// asked as the spell begins to be cast (CR 601.3), so an opponent who loses counters afterwards changes nothing.
fn corrupted_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    this_card_is_in_your_graveyard(q, asker) && !opponents_with_three_or_more_poison_counters(q, asker.controller).is_empty()
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_beast),
    ways: &[flashback::way(cost("{2}{G}"), "Corrupted \u{2014} As long as an opponent has three or more poison counters and this card is in your graveyard, it has flashback {2}{G}. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")
        .condition(corrupted_in_your_graveyard)],
    ..oracle::VIRAL_SPAWNING
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_BEAST];
