use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Dusk: "Destroy all creatures with power 3 or greater." Each creature's power is read as the spell resolves (CR 608.2h),
/// and they are destroyed at once (CR 701.8a, 101.4), whoever controls them; a creature with no power is not among them.
fn destroy_power_three_or_greater(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.chars(id).power.is_some_and(|p| p >= 3))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// Dawn: "Return all creature cards with power 2 or less from your graveyard to your hand." The cards are those in the
/// controller's graveyard as it resolves (the spell itself is on the stack, CR 702.127a) and they move together (CR 400.3,
/// 101.4). Power is read from the graveyard, where a card's characteristic-defining power still applies (CR 604.3).
fn return_power_two_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .state()
        .zone(Zone::graveyard(item.controller))
        .iter()
        .copied()
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.chars(card).power.is_some_and(|p| p <= 2))
        .collect();
    g.return_to_hand(&cards);
    Ok(())
}

pub static DUSK: CardDef = CardDef { spell: spell(&[], destroy_power_three_or_greater), ..oracle::DUSK };

pub static DAWN: CardDef = CardDef { spell: spell(&[], return_power_two_or_less), ..oracle::DAWN };

pub static CARD: CardDef = CardDef { split: Some((&DUSK, &DAWN)), ..oracle::DUSK_DAWN };

pub static EXTRA: &[&CardDef] = &[&DUSK, &DAWN];
