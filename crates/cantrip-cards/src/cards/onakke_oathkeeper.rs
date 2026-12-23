use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures can't attack planeswalkers you control unless their controller pays {1} for each creature they control that's
/// attacking a planeswalker you control." (CR 508.1d, 508.1h) as a `CardDef::attack_costs` entry: each creature attacking a
/// planeswalker the source's controller controls costs {1} to declare. A creature attacking the player, or a battle, costs
/// nothing; the source's controller's planeswalkers are the only ones this taxes.
fn attacking_your_planeswalker_costs_one(q: &dyn Query, asker: &Asker, _: ObjectId, target: Target) -> Option<ManaCost> {
    let Target::Object(planeswalker) = target else { return None };
    (q.chars(planeswalker).is(CardType::Planeswalker) && q.controller(planeswalker) == asker.controller)
        .then_some(ManaCost { generic: 1, ..ManaCost::ZERO })
}

/// "Target planeswalker card in your graveyard" (CR 115.1).
fn planeswalker_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Planeswalker])
}

pub static CARD: CardDef = CardDef {
    attack_costs: &[attacking_your_planeswalker_costs_one],
    abilities: &[ability(
        cost("{4}{W}{W}").and(EXILE_THIS),
        effects::return_first_target_to_battlefield,
        "{4}{W}{W}, Exile this card from your graveyard: Return target planeswalker card from your graveyard to the battlefield.",
    )
    .targets(&[target(planeswalker_card_in_your_graveyard)])
    .from(ZoneKind::Graveyard)],
    ..oracle::ONAKKE_OATHKEEPER
};
